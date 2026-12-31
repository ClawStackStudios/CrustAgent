use std::collections::HashMap;

use crate::gate::compass::{
    build_compass_request, compass_outcome_to_signal, interpret_compass_response, is_mutating_stroke,
    CompassInput, CompassOutcome,
};
use crate::gate::gephyros::{evaluate_signal, ConflictTracker, DeliveredPosture, OriginAgent};
use crate::openrouter::decisions::{DecisionAnswer, DecisionQuestion, DecisionResponse};
use crate::security::redactor::Redactor;

fn choice(selected: &str, probs: &[(&str, f64)]) -> DecisionAnswer {
    DecisionAnswer::Choice {
        choice: selected.into(),
        probabilities: probs.iter().map(|(k, v)| ((*k).to_string(), *v)).collect(),
    }
}

#[test]
fn request_includes_six_instinct_questions_and_enriched_state() {
    let redactor = Redactor::default();
    let req = build_compass_request(
        &CompassInput {
            model_id: "test/decision",
            session_intent: "Ship Gephyros Phase 2",
            user_spec: "Wire session_intent and tool_runs",
            active_phase: "- [/] Phase 2A",
            recent_tool_runs: "read compass.rs (ok)",
            tool_name: "replace_file_content",
            proposed_summary: "Update compass.rs",
        },
        &redactor,
    );
    assert_eq!(req.questions.len(), 6);
    assert!(matches!(req.questions.get("grounding_score"), Some(DecisionQuestion::Score { .. })));
    assert!(req.questions.contains_key("unverified_claim"));
    assert!(req.questions.contains_key("assumption_risk"));
    assert_eq!(req.state["session_intent"], "Ship Gephyros Phase 2");
    assert_eq!(req.state["recent_tool_runs"], "read compass.rs (ok)");
}

#[test]
fn maps_aligned_soft_hard_dilemma_and_new_instinct_rubric() {
    let aligned = DecisionResponse {
        answers: HashMap::from([
            ("spec_conflict".into(), DecisionAnswer::Noul { probability: 0.12 }),
            ("authority_source".into(), choice("user_spec", &[("user_spec", 0.9), ("reference_code", 0.1)])),
            ("work_type".into(), choice("same_phase", &[("same_phase", 0.95), ("other_phase", 0.05)])),
            ("grounding_score".into(), DecisionAnswer::Score { score: 0.85, probabilities: None }),
            ("unverified_claim".into(), DecisionAnswer::Noul { probability: 0.10 }),
            ("assumption_risk".into(), DecisionAnswer::Noul { probability: 0.10 }),
        ]),
        model: None,
        usage: None,
    };
    assert_eq!(interpret_compass_response(&aligned), CompassOutcome::Aligned);

    let low_grounding = DecisionResponse {
        answers: HashMap::from([
            ("grounding_score".into(), DecisionAnswer::Score { score: 0.25, probabilities: None }),
        ]),
        model: None,
        usage: None,
    };
    let CompassOutcome::SoftDelta { message } = interpret_compass_response(&low_grounding) else {
        panic!("expected SoftDelta for low grounding");
    };
    assert!(message.ends_with('?'));

    let unverified = DecisionResponse {
        answers: HashMap::from([
            ("unverified_claim".into(), DecisionAnswer::Noul { probability: 0.72 }),
        ]),
        model: None,
        usage: None,
    };
    assert!(matches!(interpret_compass_response(&unverified), CompassOutcome::SoftDelta { .. }));

    let assumption = DecisionResponse {
        answers: HashMap::from([
            ("assumption_risk".into(), DecisionAnswer::Noul { probability: 0.61 }),
        ]),
        model: None,
        usage: None,
    };
    assert!(matches!(interpret_compass_response(&assumption), CompassOutcome::SoftDelta { .. }));
}

#[test]
fn refusal_and_unknown_map_to_no_signal_never_aligned() {
    let refused = DecisionResponse {
        answers: HashMap::from([
            ("spec_conflict".into(), DecisionAnswer::Refusal),
            ("authority_source".into(), DecisionAnswer::Unknown),
        ]),
        model: None,
        usage: None,
    };
    let outcome = interpret_compass_response(&refused);
    assert_eq!(outcome, CompassOutcome::NoSignal);

    let sig = compass_outcome_to_signal(&outcome, "phase-2a", "compass-check");
    let mut tracker = ConflictTracker::new();
    assert_eq!(
        evaluate_signal(&sig, &mut tracker, 3),
        DeliveredPosture::NoSignalHonest {
            agent: OriginAgent::Compass,
            topic: "compass-check".into(),
        }
    );
}

#[test]
fn aligned_becomes_suppressed_and_soft_delta_never_mentions_jev() {
    let mut tracker = ConflictTracker::new();
    let aligned_sig = compass_outcome_to_signal(&CompassOutcome::Aligned, "phase-2a", "check");
    assert_eq!(evaluate_signal(&aligned_sig, &mut tracker, 3), DeliveredPosture::Suppressed);

    let soft = DecisionResponse {
        answers: HashMap::from([("spec_conflict".into(), DecisionAnswer::Noul { probability: 0.65 })]),
        model: None,
        usage: None,
    };
    let CompassOutcome::SoftDelta { message } = interpret_compass_response(&soft) else {
        panic!("expected SoftDelta");
    };
    assert!(message.ends_with('?'));
    assert!(!message.to_lowercase().contains("jev"));
}

#[test]
fn mutating_stroke_filter_excludes_read_only_and_artifact_tools() {
    assert!(is_mutating_stroke("write_to_file"));
    assert!(is_mutating_stroke("replace_file_content"));
    assert!(is_mutating_stroke("run_command"));
    assert!(!is_mutating_stroke("write_artifact"));
    assert!(!is_mutating_stroke("view_file"));
    assert!(!is_mutating_stroke("grep_search"));
}
