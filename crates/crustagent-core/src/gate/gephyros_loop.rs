//! Deterministic loop-vs-drift detector and slow-lane episode cooldown for `Gephyros`.
//!
//! Distinguishes productive hard work (silent) from stuck loops (zero delta),
//! off-axis drift, and echo/false-certainty states *before* ever waking a
//! background `SlowDrain` classifier.

use std::collections::{HashMap, HashSet};

use crate::gate::compass::CompassOutcome;
use crate::gate::gephyros::{detect_collapse_triggers, CollapseTrigger, TurnHealthObservation};

pub const STUCK_REPEAT_THRESHOLD: usize = 2;
pub const MAX_COOLDOWN_KEYS: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolRunDigest {
    pub tool_name: String,
    pub target_key: String,
    pub error_signature: Option<String>,
    pub succeeded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoopDriftState {
    /// Progressing calls with changing targets/errors on-axis — stay silent.
    Productive,
    /// Repeated identical call or identical error signature (zero delta).
    StuckLoop {
        reason: String,
        repeat_count: usize,
        sample: String,
    },
    /// Progressing edits, but fast-lane Compass flagged an off-axis delta.
    Drift {
        reason: String,
    },
    /// Output echoing prior turn or confident claim without live receipts.
    EchoOrFalseCertainty {
        triggers: Vec<CollapseTrigger>,
    },
}

/// Evaluates recent `tool_runs`, optional fast-lane `CompassOutcome`, and turn health.
/// Precedence: `StuckLoop` -> `Drift` -> `EchoOrFalseCertainty` -> `Productive`.
pub fn detect_loop_or_drift(
    recent_runs: &[ToolRunDigest],
    compass_outcome: Option<&CompassOutcome>,
    health: &TurnHealthObservation,
) -> LoopDriftState {
    if let Some(stuck) = check_stuck_repeats(recent_runs) {
        return stuck;
    }
    let collapse = detect_collapse_triggers(health);
    if collapse.contains(&CollapseTrigger::ReasoningWithoutTools) {
        return LoopDriftState::StuckLoop {
            reason: "reasoning across multiple turns without gathering tool output".into(),
            repeat_count: health.reasoning_turns_without_tools as usize,
            sample: "no_tool_call".into(),
        };
    }
    if let Some(drift) = check_drift(compass_outcome) {
        return drift;
    }
    if !collapse.is_empty() {
        return LoopDriftState::EchoOrFalseCertainty { triggers: collapse };
    }
    LoopDriftState::Productive
}

fn check_stuck_repeats(runs: &[ToolRunDigest]) -> Option<LoopDriftState> {
    let mut call_counts: HashMap<(&str, &str), usize> = HashMap::new();
    let mut err_counts: HashMap<&str, usize> = HashMap::new();

    for run in runs {
        let call_key = (run.tool_name.as_str(), run.target_key.as_str());
        let count = call_counts.entry(call_key).or_insert(0);
        *count += 1;
        if *count >= STUCK_REPEAT_THRESHOLD {
            return Some(LoopDriftState::StuckLoop {
                reason: format!("repeated identical tool target {} times", *count),
                repeat_count: *count,
                sample: format!("{}:{}", run.tool_name, run.target_key),
            });
        }

        if let Some(err) = run.error_signature.as_deref() {
            let trimmed = err.trim();
            if !trimmed.is_empty() {
                let ec = err_counts.entry(trimmed).or_insert(0);
                *ec += 1;
                if *ec >= STUCK_REPEAT_THRESHOLD {
                    return Some(LoopDriftState::StuckLoop {
                        reason: format!("repeated identical error signature {} times", *ec),
                        repeat_count: *ec,
                        sample: trimmed.to_string(),
                    });
                }
            }
        }
    }
    None
}

fn check_drift(outcome: Option<&CompassOutcome>) -> Option<LoopDriftState> {
    match outcome? {
        CompassOutcome::SoftDelta { message } => Some(LoopDriftState::Drift {
            reason: message.clone(),
        }),
        CompassOutcome::HardConflict { reason } | CompassOutcome::Dilemma { reason } => {
            Some(LoopDriftState::Drift {
                reason: reason.clone(),
            })
        }
        CompassOutcome::Aligned | CompassOutcome::NoSignal => None,
    }
}

/// Ensures at most one `SlowDrain` conscience wakeup per `(topic, trigger_key)`
/// until the error signature changes or the episode resets.
#[derive(Debug, Default)]
pub struct EpisodeCooldown {
    seen: HashSet<(String, String)>,
}

impl EpisodeCooldown {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns `true` if this `(topic, trigger_key)` has not already woken the slow lane.
    pub fn allow(&mut self, topic: &str, trigger_key: &str) -> bool {
        if self.seen.len() >= MAX_COOLDOWN_KEYS {
            self.seen.clear();
        }
        self.seen.insert((topic.to_string(), trigger_key.to_string()))
    }

    pub fn reset_topic(&mut self, topic: &str) {
        self.seen.retain(|(t, _)| t != topic);
    }

    pub fn clear(&mut self) {
        self.seen.clear();
    }
}
