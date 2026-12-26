use crate::gate::gephyros::{
    detect_collapse_triggers, evaluate_signal, format_collapse_nudge, ActionIntent, CallosalSignal,
    CollapseTrigger, ConflictTracker, DeliveredPosture, OriginAgent, PrecisionWeight, RelayLane,
    SignalType, TurnHealthObservation, DEFAULT_CONFLICT_THRESHOLD, MAX_CONFLICT_POSITIONS,
    MAX_TRACKED_TOPICS,
};

fn base_signal(origin: OriginAgent) -> CallosalSignal {
    CallosalSignal {
        origin_agent: origin,
        signal_type: SignalType::Observation,
        action_intent: ActionIntent::Inform,
        lane: RelayLane::FastInterrupt,
        completeness: 0.9,
        confidence: 0.9,
        context_snapshot: Some("task: phase-1 | file: gate/gephyros.rs".into()),
        degradation_reason: None,
        topic: "scope-check".into(),
        payload: "aligned".into(),
    }
}

#[test]
fn gate_veto_is_segregated_even_when_partial() {
    let mut tracker = ConflictTracker::new();
    let mut s = base_signal(OriginAgent::Gate);
    s.action_intent = ActionIntent::Veto;
    s.completeness = 0.1;
    s.confidence = f64::NAN;
    s.context_snapshot = None;
    s.degradation_reason = Some("blocked command".into());

    assert_eq!(
        evaluate_signal(&s, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
        DeliveredPosture::HardVeto {
            reason: "blocked command".into(),
            payload: "aligned".into(),
        }
    );
}

#[test]
fn non_gate_veto_still_respects_partial_guard() {
    let mut tracker = ConflictTracker::new();
    let mut s = base_signal(OriginAgent::Compass);
    s.action_intent = ActionIntent::Veto;
    s.confidence = 0.3;

    assert!(matches!(
        evaluate_signal(&s, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
        DeliveredPosture::Hypothesis { .. }
    ));
}

#[test]
fn no_signal_returns_honest_absence() {
    let mut tracker = ConflictTracker::new();
    let mut s = base_signal(OriginAgent::Dreamer);
    s.signal_type = SignalType::NoSignal;
    s.topic = "recent-patterns".into();

    assert_eq!(
        evaluate_signal(&s, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
        DeliveredPosture::NoSignalHonest {
            agent: OriginAgent::Dreamer,
            topic: "recent-patterns".into(),
        }
    );
}

#[test]
fn nan_infinite_and_out_of_range_scores_downgrade_to_hypothesis() {
    let mut tracker = ConflictTracker::new();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 0.49, 1.01] {
        let mut s = base_signal(OriginAgent::Compass);
        s.confidence = bad;
        assert!(
            matches!(
                evaluate_signal(&s, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
                DeliveredPosture::Hypothesis { .. }
            ),
            "expected Hypothesis for confidence={bad}"
        );

        let mut s2 = base_signal(OriginAgent::Compass);
        s2.completeness = bad;
        assert!(
            matches!(
                evaluate_signal(&s2, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
                DeliveredPosture::Hypothesis { .. }
            ),
            "expected Hypothesis for completeness={bad}"
        );
    }
}

#[test]
fn missing_or_blank_context_from_external_agent_forbids_causal_story() {
    let mut tracker = ConflictTracker::new();
    for snap in [None, Some(""), Some("   \t\n ")] {
        let mut ext = base_signal(OriginAgent::Dreamer);
        ext.context_snapshot = snap.map(str::to_string);
        assert!(matches!(
            evaluate_signal(&ext, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
            DeliveredPosture::FlagWithoutCausalStory {
                origin: OriginAgent::Dreamer,
                ..
            }
        ));
    }

    let mut self_sig = base_signal(OriginAgent::Harness);
    self_sig.context_snapshot = None;
    assert!(matches!(
        evaluate_signal(&self_sig, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
        DeliveredPosture::SilentRelay {
            precision: PrecisionWeight::High,
            ..
        }
    ));
}

#[test]
fn ignore_returns_suppressed_and_hold_stays_explicit() {
    let mut tracker = ConflictTracker::new();
    let mut ign = base_signal(OriginAgent::Compass);
    ign.action_intent = ActionIntent::Ignore;
    assert_eq!(
        evaluate_signal(&ign, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
        DeliveredPosture::Suppressed
    );

    let mut hold = base_signal(OriginAgent::Forgetter);
    hold.action_intent = ActionIntent::Hold;
    hold.lane = RelayLane::SlowDrain;
    assert_eq!(
        evaluate_signal(&hold, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
        DeliveredPosture::Hold {
            origin: OriginAgent::Forgetter,
            lane: RelayLane::SlowDrain,
            payload: "aligned".into(),
        }
    );
}

#[test]
fn sustained_conflict_escalates_at_threshold_bounds_positions_and_resets() {
    let mut tracker = ConflictTracker::new();
    for i in 1..=2 {
        let mut s = base_signal(OriginAgent::Compass);
        s.action_intent = ActionIntent::Escalate;
        s.context_snapshot = Some(format!("snap-{i}"));
        assert!(matches!(
            evaluate_signal(&s, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
            DeliveredPosture::SilentRelay { .. }
        ));
    }

    for i in 3..=6 {
        let mut s = base_signal(OriginAgent::Compass);
        s.action_intent = ActionIntent::Escalate;
        s.context_snapshot = Some(format!("snap-{i}"));
        let posture = evaluate_signal(&s, &mut tracker, DEFAULT_CONFLICT_THRESHOLD);
        let DeliveredPosture::EscalateConflict { count, positions, .. } = posture else {
            panic!("expected EscalateConflict at cycle {i}");
        };
        assert_eq!(count, i);
        assert!(positions.len() <= MAX_CONFLICT_POSITIONS);
        if i == 6 {
            assert_eq!(positions, vec!["snap-3", "snap-4", "snap-5", "snap-6"]);
        }
    }

    tracker.reset("scope-check");
    let mut after_reset = base_signal(OriginAgent::Compass);
    after_reset.action_intent = ActionIntent::Escalate;
    assert!(matches!(
        evaluate_signal(&after_reset, &mut tracker, DEFAULT_CONFLICT_THRESHOLD),
        DeliveredPosture::SilentRelay { .. }
    ));
}

#[test]
fn conflict_tracker_caps_tracked_topics() {
    let mut tracker = ConflictTracker::new();
    for i in 0..(MAX_TRACKED_TOPICS + 10) {
        tracker.record(&format!("topic-{i}"), "snap");
    }
    assert_eq!(tracker.len(), MAX_TRACKED_TOPICS);
}

#[test]
fn healthy_default_observation_fires_zero_collapse_triggers() {
    let triggers = detect_collapse_triggers(&TurnHealthObservation::default());
    assert!(triggers.is_empty());
    assert_eq!(format_collapse_nudge(&triggers), None);
}

#[test]
fn each_collapse_trigger_fires_individually_and_formats_socratic_nudge() {
    let cases = [
        (
            TurnHealthObservation {
                log_updated_recently: false,
                ..Default::default()
            },
            CollapseTrigger::LogStoppedUpdating,
        ),
        (
            TurnHealthObservation {
                human_shape_present: false,
                ..Default::default()
            },
            CollapseTrigger::HumanShapeAbsent,
        ),
        (
            TurnHealthObservation {
                output_echoes_prior: true,
                ..Default::default()
            },
            CollapseTrigger::OutputEchoingPrior,
        ),
        (
            TurnHealthObservation {
                reasoning_turns_without_tools: 2,
                ..Default::default()
            },
            CollapseTrigger::ReasoningWithoutTools,
        ),
        (
            TurnHealthObservation {
                high_confidence_empty_unverified: true,
                ..Default::default()
            },
            CollapseTrigger::HighConfidenceEmptyUnverified,
        ),
    ];

    for (obs, expected) in cases {
        let fired = detect_collapse_triggers(&obs);
        assert_eq!(fired, vec![expected]);
        let nudge = format_collapse_nudge(&fired).expect("nudge must exist");
        assert!(nudge.ends_with('?'), "expected Socratic question: {nudge}");
    }
}

#[test]
fn precision_weight_matches_contract() {
    assert_eq!(OriginAgent::Harness.precision_weight(), PrecisionWeight::High);
    assert_eq!(OriginAgent::Gate.precision_weight(), PrecisionWeight::High);
    assert_eq!(OriginAgent::BlindAuditor.precision_weight(), PrecisionWeight::High);
    assert_eq!(OriginAgent::Dreamer.precision_weight(), PrecisionWeight::Medium);
    assert_eq!(OriginAgent::Forgetter.precision_weight(), PrecisionWeight::Medium);
    assert_eq!(OriginAgent::Compass.precision_weight(), PrecisionWeight::Low);
}
