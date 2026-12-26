use crate::gate::compass::CompassOutcome;
use crate::gate::gephyros::{CollapseTrigger, TurnHealthObservation};
use crate::gate::gephyros_loop::{
    detect_loop_or_drift, EpisodeCooldown, LoopDriftState, ToolRunDigest, MAX_COOLDOWN_KEYS,
};

fn ok_run(tool: &str, target: &str) -> ToolRunDigest {
    ToolRunDigest {
        tool_name: tool.into(),
        target_key: target.into(),
        error_signature: None,
        succeeded: true,
    }
}

fn err_run(tool: &str, target: &str, err: &str) -> ToolRunDigest {
    ToolRunDigest {
        tool_name: tool.into(),
        target_key: target.into(),
        error_signature: Some(err.into()),
        succeeded: false,
    }
}

#[test]
fn productive_hard_work_stays_silent() {
    let runs = [
        err_run("run_command", "cargo test a", "E0308 mismatch line 10"),
        ok_run("read_file", "src/a.rs"),
        err_run("run_command", "cargo test b", "E0425 missing symbol line 44"),
    ];
    let state = detect_loop_or_drift(
        &runs,
        Some(&CompassOutcome::Aligned),
        &TurnHealthObservation::default(),
    );
    assert_eq!(state, LoopDriftState::Productive);
}

#[test]
fn detects_stuck_loop_on_repeated_target_or_error_or_no_tools() {
    let repeat_target = [ok_run("read_file", "src/a.rs"), ok_run("read_file", "src/a.rs")];
    assert!(matches!(
        detect_loop_or_drift(&repeat_target, None, &TurnHealthObservation::default()),
        LoopDriftState::StuckLoop { repeat_count: 2, .. }
    ));

    let repeat_err = [
        err_run("run_command", "cargo test 1", "missing reactor"),
        err_run("run_command", "cargo test 2", "missing reactor"),
    ];
    assert!(matches!(
        detect_loop_or_drift(&repeat_err, None, &TurnHealthObservation::default()),
        LoopDriftState::StuckLoop { repeat_count: 2, .. }
    ));

    let no_tools = TurnHealthObservation {
        reasoning_turns_without_tools: 3,
        ..Default::default()
    };
    assert!(matches!(
        detect_loop_or_drift(&[], None, &no_tools),
        LoopDriftState::StuckLoop { repeat_count: 3, .. }
    ));
}

#[test]
fn detects_drift_without_false_alarm_on_no_signal() {
    let runs = [ok_run("replace_file_content", "unrelated.rs")];
    assert_eq!(
        detect_loop_or_drift(&runs, Some(&CompassOutcome::NoSignal), &TurnHealthObservation::default()),
        LoopDriftState::Productive
    );

    let soft = CompassOutcome::SoftDelta {
        message: "Which line authorizes touching unrelated.rs?".into(),
    };
    assert!(matches!(
        detect_loop_or_drift(&runs, Some(&soft), &TurnHealthObservation::default()),
        LoopDriftState::Drift { .. }
    ));
}

#[test]
fn detects_echo_or_false_certainty() {
    let obs = TurnHealthObservation {
        output_echoes_prior: true,
        high_confidence_empty_unverified: true,
        ..Default::default()
    };
    let state = detect_loop_or_drift(&[], None, &obs);
    let LoopDriftState::EchoOrFalseCertainty { triggers } = state else {
        panic!("expected EchoOrFalseCertainty");
    };
    assert!(triggers.contains(&CollapseTrigger::OutputEchoingPrior));
    assert!(triggers.contains(&CollapseTrigger::HighConfidenceEmptyUnverified));
}

#[test]
fn episode_cooldown_gates_duplicate_wakeups_and_resets() {
    let mut cd = EpisodeCooldown::new();
    assert!(cd.allow("topic-a", "err-1"));
    assert!(!cd.allow("topic-a", "err-1"));
    assert!(cd.allow("topic-a", "err-2"));

    cd.reset_topic("topic-a");
    assert!(cd.allow("topic-a", "err-1"));

    for i in 0..(MAX_COOLDOWN_KEYS + 5) {
        assert!(cd.allow(&format!("t-{i}"), "e"));
    }
}
