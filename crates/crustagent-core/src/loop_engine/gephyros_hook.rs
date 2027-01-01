//! Live `LoopEngine` runtime bridge for Gephyros (Issue #1).
//!
//! Hosts conversation-persistent `ConflictTracker`, `EpisodeCooldown`, and
//! `ConscienceQueue` in memory alongside `ConversationContextCache` — zero
//! SQLite migrations and zero spend on `Productive` turns.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tokio_util::sync::CancellationToken;

use crate::brain::db::BrainDb;
use crate::brain::types::AppSettings;
use crate::gate::compass::CompassOutcome;
use crate::gate::gephyros::{
    evaluate_signal, CallosalSignal, ConflictTracker, DeliveredPosture, TurnHealthObservation,
    DEFAULT_CONFLICT_THRESHOLD,
};
use crate::gate::gephyros_conscience::{
    build_conscience_prompt_with_memory, formulate_conscience_question, ConscienceQueue,
};
use crate::gate::gephyros_loop::{
    detect_loop_or_drift, EpisodeCooldown, LoopDriftState, ToolRunDigest,
};
use crate::openrouter::LlmClient;
use crate::security::redactor::Redactor;

const MAX_TRACKED_CONVERSATIONS: usize = 64;
const RECENT_RUN_WINDOW: usize = 6;

#[derive(Debug, Default)]
pub struct GephyrosRuntime {
    trackers: HashMap<String, ConflictTracker>,
    cooldowns: HashMap<String, EpisodeCooldown>,
    last_outcomes: HashMap<String, CompassOutcome>,
    memory_indexes: HashMap<String, String>,
    pub conscience_queue: ConscienceQueue,
}

impl GephyrosRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    /// Caches the latest shared `<= 1,500`-char `## Indexed Memory` string for a conversation.
    pub fn set_memory_index(&mut self, conv_id: &str, index: String) {
        self.evict_if_full(conv_id);
        self.memory_indexes.insert(conv_id.to_string(), index);
    }

    pub fn memory_index(&self, conv_id: &str) -> String {
        self.memory_indexes.get(conv_id).cloned().unwrap_or_default()
    }

    /// Evaluates a `CallosalSignal` against this conversation's persistent `ConflictTracker`.
    pub fn evaluate_compass_signal(
        &mut self,
        conv_id: &str,
        outcome: &CompassOutcome,
        signal: &CallosalSignal,
    ) -> DeliveredPosture {
        self.evict_if_full(conv_id);
        self.last_outcomes.insert(conv_id.to_string(), outcome.clone());
        let tracker = self.trackers.entry(conv_id.to_string()).or_default();
        evaluate_signal(signal, tracker, DEFAULT_CONFLICT_THRESHOLD)
    }

    /// Evaluates a slow-lane conscience signal against the same persistent `ConflictTracker`.
    pub fn evaluate_conscience_signal(
        &mut self,
        conv_id: &str,
        signal: &CallosalSignal,
    ) -> DeliveredPosture {
        self.evict_if_full(conv_id);
        let tracker = self.trackers.entry(conv_id.to_string()).or_default();
        evaluate_signal(signal, tracker, DEFAULT_CONFLICT_THRESHOLD)
    }

    /// Runs deterministic loop-vs-drift monitoring and gates slow-lane wakeups by cooldown.
    /// Returns `None` on `Productive` turns or duplicate `(conv_id, trigger_key)` episodes.
    pub fn record_drift_check(
        &mut self,
        conv_id: &str,
        recent_runs: &[ToolRunDigest],
        health: &TurnHealthObservation,
    ) -> Option<LoopDriftState> {
        self.evict_if_full(conv_id);
        let outcome = self.last_outcomes.get(conv_id);
        let state = detect_loop_or_drift(recent_runs, outcome, health);
        let trigger_key = match &state {
            LoopDriftState::Productive => return None,
            LoopDriftState::StuckLoop { sample, .. } => format!("stuck:{sample}"),
            LoopDriftState::Drift { reason } => format!("drift:{reason}"),
            LoopDriftState::EchoOrFalseCertainty { triggers } => format!("echo:{triggers:?}"),
        };
        let cooldown = self.cooldowns.entry(conv_id.to_string()).or_default();
        cooldown.allow(conv_id, &trigger_key).then_some(state)
    }

    pub fn take_conscience_probe(&self, conv_id: &str) -> Option<String> {
        self.conscience_queue.take(conv_id)
    }

    pub fn push_conscience_probe(&self, conv_id: &str, question: &str) {
        self.conscience_queue.push(conv_id, question);
    }

    fn evict_if_full(&mut self, incoming: &str) {
        if self.trackers.len() >= MAX_TRACKED_CONVERSATIONS && !self.trackers.contains_key(incoming)
        {
            self.trackers.clear();
            self.cooldowns.clear();
            self.last_outcomes.clear();
            self.memory_indexes.clear();
        }
    }
}

/// Converts the most recent `tool_runs` rows into compact `ToolRunDigest` records.
pub fn recent_tool_run_digests(db: &BrainDb, conv_id: &str, redactor: &Redactor) -> Vec<ToolRunDigest> {
    let Ok(runs) = db.list_tool_runs(conv_id) else {
        return Vec::new();
    };
    runs.into_iter()
        .rev()
        .take(RECENT_RUN_WINDOW)
        .rev()
        .map(|r| {
            let succeeded = matches!(r.status.as_str(), "ok" | "completed" | "succeeded");
            let error_signature = (!succeeded)
                .then(|| {
                    let snippet: String = r.tool_summary.chars().take(120).collect();
                    redactor.redact(&snippet)
                })
                .filter(|s| !s.trim().is_empty());
            ToolRunDigest {
                tool_name: r.tool_name,
                target_key: redactor.redact(&r.tool_summary),
                error_signature,
                succeeded,
            }
        })
        .collect()
}

/// Option A quiet slow-lane conscience trigger:
/// - Does nothing (`$0`, silent) unless `decision_model_enabled` is true.
/// - Runs deterministic `detect_loop_or_drift()` + `EpisodeCooldown` locally.
/// - Only calls `formulate_conscience_question()` when `classifier_model_id` is explicitly set.
#[allow(clippy::too_many_arguments)]
pub async fn maybe_queue_conscience_probe(
    gephyros: &Arc<Mutex<GephyrosRuntime>>,
    db: &BrainDb,
    llm: &Arc<dyn LlmClient>,
    redactor: &Arc<Redactor>,
    app_settings: &AppSettings,
    conv_id: &str,
    health: &TurnHealthObservation,
    cancel: CancellationToken,
) -> Option<String> {
    if !app_settings.decision_model_enabled {
        return None;
    }
    let digests = recent_tool_run_digests(db, conv_id, redactor);
    let (drift_state, memory_index) = {
        let mut rt = gephyros.lock().unwrap_or_else(|p| p.into_inner());
        let state = rt.record_drift_check(conv_id, &digests, health)?;
        (state, rt.memory_index(conv_id))
    };
    let Some(model) = app_settings
        .classifier_model_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        tracing::debug!(
            conversation_id = %conv_id,
            "skipping slow-lane conscience: classifier_model_id not configured"
        );
        return None;
    };
    let session_intent = db
        .get_conversation(conv_id)
        .ok()
        .and_then(|c| c.session_intent)
        .unwrap_or_default();
    let recent_delta = digests
        .iter()
        .map(|d| format!("{} [{}]: {}", d.tool_name, if d.succeeded { "ok" } else { "err" }, d.target_key))
        .collect::<Vec<_>>()
        .join(" | ");
    let prompt = build_conscience_prompt_with_memory(
        &drift_state,
        &session_intent,
        &recent_delta,
        &memory_index,
        redactor,
    )?;
    let question = formulate_conscience_question(llm.as_ref(), model, &prompt, cancel).await?;
    if let Ok(rt) = gephyros.lock() {
        rt.push_conscience_probe(conv_id, &question);
    }
    Some(question)
}
