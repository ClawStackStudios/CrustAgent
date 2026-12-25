//! `Gephyros` — Corpus Callosum deterministic monitor and collapse detector.
//!
//! Mediates between the Harness body (`Right`), optional discriminative/offline
//! sidecars (`Compass`, `Dreamer`, `Forgetter`, `BlindAuditor`), and the primary
//! model (`Left`).

use std::collections::HashMap;

pub use crate::gate::gephyros_types::{
    ActionIntent, CallosalSignal, CollapseTrigger, DeliveredPosture, OriginAgent, PrecisionWeight,
    RelayLane, SignalType, TurnHealthObservation,
};

pub const DEFAULT_CONFLICT_THRESHOLD: u32 = 3;
pub const MAX_CONFLICT_POSITIONS: usize = 4;
pub const MAX_TRACKED_TOPICS: usize = 64;
pub const MIN_ASSERTION_SCORE: f64 = 0.5;
pub const REASONING_WITHOUT_TOOLS_THRESHOLD: u32 = 2;

#[derive(Debug, Clone)]
struct ConflictEntry {
    count: u32,
    last_seq: u64,
    positions: Vec<String>,
}

/// Bounded in-memory tracker for sustained-conflict escalation (rdACC analog).
#[derive(Debug, Default)]
pub struct ConflictTracker {
    seq: u64,
    entries: HashMap<String, ConflictEntry>,
}

impl ConflictTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&mut self, topic: &str, snapshot: &str) -> (u32, Vec<String>) {
        self.seq = self.seq.wrapping_add(1);
        if !self.entries.contains_key(topic) && self.entries.len() >= MAX_TRACKED_TOPICS {
            self.evict_oldest();
        }
        let entry = self.entries.entry(topic.to_string()).or_insert(ConflictEntry {
            count: 0,
            last_seq: 0,
            positions: Vec::new(),
        });
        entry.count = entry.count.saturating_add(1);
        entry.last_seq = self.seq;
        if !snapshot.trim().is_empty() {
            if entry.positions.len() >= MAX_CONFLICT_POSITIONS {
                entry.positions.remove(0);
            }
            entry.positions.push(snapshot.to_string());
        }
        (entry.count, entry.positions.clone())
    }

    pub fn reset(&mut self, topic: &str) {
        self.entries.remove(topic);
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn evict_oldest(&mut self) {
        let oldest = self
            .entries
            .iter()
            .min_by_key(|(_, e)| e.last_seq)
            .map(|(k, _)| k.clone());
        if let Some(key) = oldest {
            self.entries.remove(&key);
        }
    }
}

fn is_sufficient_score(v: f64) -> bool {
    v.is_finite() && (MIN_ASSERTION_SCORE..=1.0).contains(&v)
}

fn has_context_snapshot(snapshot: Option<&str>) -> bool {
    snapshot.is_some_and(|s| !s.trim().is_empty())
}

/// Evaluates a `CallosalSignal` before the primary model ever sees it.
/// Evaluation order is load-bearing: segregated `Gate` vetoes run first,
/// followed by `NoSignal` honesty, `NaN`-safe partial-signal downgrade,
/// missing-context guard, explicit `Ignore`/`Hold`, and sustained conflict.
pub fn evaluate_signal(
    signal: &CallosalSignal,
    tracker: &mut ConflictTracker,
    threshold: u32,
) -> DeliveredPosture {
    if signal.origin_agent == OriginAgent::Gate && signal.action_intent == ActionIntent::Veto {
        let reason = signal
            .degradation_reason
            .clone()
            .unwrap_or_else(|| "policy gate veto".into());
        return DeliveredPosture::HardVeto {
            reason,
            payload: signal.payload.clone(),
        };
    }
    if signal.signal_type == SignalType::NoSignal {
        return DeliveredPosture::NoSignalHonest {
            agent: signal.origin_agent,
            topic: signal.topic.clone(),
        };
    }
    if !is_sufficient_score(signal.completeness) || !is_sufficient_score(signal.confidence) {
        let reason = signal
            .degradation_reason
            .clone()
            .unwrap_or_else(|| "insufficient or non-finite signal score".into());
        return DeliveredPosture::Hypothesis {
            reason,
            payload: signal.payload.clone(),
        };
    }
    if signal.origin_agent != OriginAgent::Harness
        && !has_context_snapshot(signal.context_snapshot.as_deref())
    {
        return DeliveredPosture::FlagWithoutCausalStory {
            origin: signal.origin_agent,
            payload: signal.payload.clone(),
        };
    }
    if signal.action_intent == ActionIntent::Ignore {
        return DeliveredPosture::Suppressed;
    }
    if signal.action_intent == ActionIntent::Hold {
        return DeliveredPosture::Hold {
            origin: signal.origin_agent,
            lane: signal.lane,
            payload: signal.payload.clone(),
        };
    }
    if matches!(signal.action_intent, ActionIntent::Escalate)
        || signal.signal_type == SignalType::Alert
    {
        let snapshot = signal.context_snapshot.as_deref().unwrap_or("");
        let (count, positions) = tracker.record(&signal.topic, snapshot);
        if count >= threshold.max(1) {
            return DeliveredPosture::EscalateConflict {
                topic: signal.topic.clone(),
                count,
                positions,
            };
        }
    }
    DeliveredPosture::SilentRelay {
        lane: signal.lane,
        intent: signal.action_intent,
        precision: signal.origin_agent.precision_weight(),
        payload: signal.payload.clone(),
    }
}

/// Checks all 5 silent collapse triggers deterministically from turn health state.
pub fn detect_collapse_triggers(obs: &TurnHealthObservation) -> Vec<CollapseTrigger> {
    let mut fired = Vec::new();
    if !obs.log_updated_recently {
        fired.push(CollapseTrigger::LogStoppedUpdating);
    }
    if !obs.human_shape_present {
        fired.push(CollapseTrigger::HumanShapeAbsent);
    }
    if obs.output_echoes_prior {
        fired.push(CollapseTrigger::OutputEchoingPrior);
    }
    if obs.reasoning_turns_without_tools >= REASONING_WITHOUT_TOOLS_THRESHOLD {
        fired.push(CollapseTrigger::ReasoningWithoutTools);
    }
    if obs.high_confidence_empty_unverified {
        fired.push(CollapseTrigger::HighConfidenceEmptyUnverified);
    }
    fired
}

/// Formats fired collapse triggers as calm, Socratic tail-only questions.
pub fn format_collapse_nudge(triggers: &[CollapseTrigger]) -> Option<String> {
    if triggers.is_empty() {
        return None;
    }
    let prompts: Vec<&str> = triggers
        .iter()
        .map(|t| match t {
            CollapseTrigger::LogStoppedUpdating => {
                "What live file read or command would confirm reality since the log stopped updating?"
            }
            CollapseTrigger::HumanShapeAbsent => {
                "With no recent user steering, which assumption deserves an extra check before cutting?"
            }
            CollapseTrigger::OutputEchoingPrior => {
                "What new evidence distinguishes this step from the previous turn's output?"
            }
            CollapseTrigger::ReasoningWithoutTools => {
                "Which tool call can test this hypothesis right now instead of reasoning further?"
            }
            CollapseTrigger::HighConfidenceEmptyUnverified => {
                "What concrete receipt backs this confidence, and what remains unverified?"
            }
        })
        .collect();
    Some(prompts.join(" "))
}
