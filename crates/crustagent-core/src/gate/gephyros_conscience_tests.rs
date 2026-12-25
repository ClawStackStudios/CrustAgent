use std::collections::HashMap;

use crate::gate::compass::{build_compass_request, CompassInput};
use crate::gate::gephyros::{
    evaluate_signal, ConflictTracker, DeliveredPosture, OriginAgent, PrecisionWeight, RelayLane,
};
use crate::gate::gephyros_conscience::{
    build_conscience_prompt, conscience_probe_to_signal, inject_conscience_probe,
    parse_conscience_question, ConscienceQueue, CONSCIENCE_PROBE_KEY,
};
use crate::gate::gephyros_loop::LoopDriftState;
use crate::openrouter::decisions::{DecisionAnswer, DecisionQuestion, DecisionResponse};
use crate::security::redactor::Redactor;

#[test]
fn productive_state_skips_conscience_prompt_completely() {
    let redactor = Redactor::default();
    assert_eq!(
        build_conscience_prompt(&LoopDriftState::Productive, "intent", "delta", &redactor),
        None
    );
}

#[test]
fn stuck_loop_and_drift_build_redacted_prompts() {
    let redactor = Redactor::default();
    let stuck = LoopDriftState::StuckLoop {
        reason: "repeated error".into(),
        repeat_count: 2,
        sample: "cargo test".into(),
    };
    let prompt = build_conscience_prompt(&stuck, "fix pty", "same panic twice", &redactor)
        .expect("stuck loop must produce prompt");
    assert!(prompt.contains("stuck_loop"));
    assert!(prompt.contains("fix pty"));

    let drift = LoopDriftState::Drift {
        reason: "editing unrelated file".into(),
    };
    let drift_prompt = build_conscience_prompt(&drift, "fix pty", "edited css", &redactor)
        .expect("drift must produce prompt");
    assert!(drift_prompt.contains("drift"));
}

#[test]
fn parses_and_sanitizes_conscience_questions_strictly() {
    assert_eq!(
        parse_conscience_question(r#"{"question":"Which assumption stayed unchanged across the last two failures?"}"#),
        Some("Which assumption stayed unchanged across the last two failures?".into())
    );
    assert_eq!(
        parse_conscience_question("```json\n{\"question\":\"What live file confirms this?\"}\n```"),
        Some("What live file confirms this?".into())
    );
    assert_eq!(parse_conscience_question(r#"{"question":"Not a question."}"#), None);
    assert_eq!(parse_conscience_question(r#"{"question":"Does jev agree?"}"#), None);
    assert_eq!(parse_conscience_question(r#"{"question":""}"#), None);
}

#[test]
fn conscience_queue_is_single_use_and_sanitized() {
    let q = ConscienceQueue::new();
    q.push("conv-1", "Not a question.");
    assert_eq!(q.take("conv-1"), None);

    q.push("conv-1", "What live output confirms this edit?");
    assert_eq!(
        q.take("conv-1"),
        Some("What live output confirms this edit?".into())
    );
    assert_eq!(q.take("conv-1"), None);
}

#[test]
fn injects_conscience_probe_as_seventh_question() {
    let redactor = Redactor::default();
    let mut req = build_compass_request(
        &CompassInput {
            model_id: "test/decision",
            session_intent: "Ship Gephyros",
            user_spec: "Keep 6 core questions",
            active_phase: "- [/] Phase 2C",
            recent_tool_runs: "read file (ok)",
            tool_name: "replace_file_content",
            proposed_summary: "edit file",
        },
        &redactor,
    );
    assert_eq!(req.questions.len(), 6);
    inject_conscience_probe(&mut req, "Which assumption stayed unchanged?");
    assert_eq!(req.questions.len(), 7);
    assert!(matches!(
        req.questions.get(CONSCIENCE_PROBE_KEY),
        Some(DecisionQuestion::Noul { .. })
    ));
}

#[test]
fn conscience_probe_routes_through_gephyros_slow_lane() {
    let mut tracker = ConflictTracker::new();
    let q = "Which assumption stayed unchanged?";

    let missing = DecisionResponse {
        answers: HashMap::new(),
        model: None,
        usage: None,
    };
    let s_missing = conscience_probe_to_signal(&missing, q, "snap", "stuck");
    assert_eq!(
        evaluate_signal(&s_missing, &mut tracker, 3),
        DeliveredPosture::NoSignalHonest {
            agent: OriginAgent::Compass,
            topic: "stuck".into(),
        }
    );

    let calm = DecisionResponse {
        answers: HashMap::from([(
            CONSCIENCE_PROBE_KEY.into(),
            DecisionAnswer::Noul { probability: 0.2 },
        )]),
        model: None,
        usage: None,
    };
    let s_calm = conscience_probe_to_signal(&calm, q, "snap", "stuck");
    assert_eq!(evaluate_signal(&s_calm, &mut tracker, 3), DeliveredPosture::Suppressed);

    let tripped = DecisionResponse {
        answers: HashMap::from([(
            CONSCIENCE_PROBE_KEY.into(),
            DecisionAnswer::Noul { probability: 0.8 },
        )]),
        model: None,
        usage: None,
    };
    let s_tripped = conscience_probe_to_signal(&tripped, q, "snap", "stuck");
    assert_eq!(
        evaluate_signal(&s_tripped, &mut tracker, 3),
        DeliveredPosture::SilentRelay {
            lane: RelayLane::SlowDrain,
            intent: crate::gate::gephyros::ActionIntent::Inform,
            precision: PrecisionWeight::Low,
            payload: q.into(),
        }
    );
}
