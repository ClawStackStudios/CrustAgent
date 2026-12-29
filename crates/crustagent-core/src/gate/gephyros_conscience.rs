//! Optional background `SlowDrain` conscience lane for `Gephyros` (Phase 2C).
//!
//! Only wakes when the deterministic loop-vs-drift detector (`gephyros_loop`)
//! fires `StuckLoop`, `Drift`, or `EchoOrFalseCertainty` — never on `Productive`
//! turns. Formulates 1 concise Socratic question for the *next* batched
//! `/api/v1/decisions` check, routed back through `Gephyros` at `Low` precision.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::gate::compass::truncate_redacted;
use crate::gate::gephyros::{ActionIntent, CallosalSignal, OriginAgent, RelayLane, SignalType};
use crate::gate::gephyros_loop::LoopDriftState;
use crate::openrouter::decisions::{DecisionAnswer, DecisionQuestion, DecisionRequest, DecisionResponse};
use crate::openrouter::sse::StreamEvent;
use crate::openrouter::{ChatRequest, LlmClient, WireMessage};
use crate::security::redactor::Redactor;

pub const CONSCIENCE_PROBE_KEY: &str = "conscience_probe";
pub const CONSCIENCE_TIMEOUT: Duration = Duration::from_secs(10);
pub const CONSCIENCE_TRIGGER_THRESHOLD: f64 = 0.50;
pub const MAX_CONSCIENCE_QUESTION_CHARS: usize = 240;

/// Single-slot per-conversation queue holding at most one tailored Socratic
/// question emitted by the background `SlowDrain` conscience lane.
#[derive(Debug, Default)]
pub struct ConscienceQueue {
    pending: Mutex<HashMap<String, String>>,
}

impl ConscienceQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores a sanitized Socratic question for the next batched Decisions check.
    pub fn push(&self, conversation_id: &str, question: &str) {
        let Some(clean) = sanitize_conscience_question(question) else {
            return;
        };
        if let Ok(mut map) = self.pending.lock() {
            map.insert(conversation_id.to_string(), clean);
        }
    }

    /// Consumes and clears the queued question (single-use per episode).
    pub fn take(&self, conversation_id: &str) -> Option<String> {
        self.pending
            .lock()
            .ok()
            .and_then(|mut map| map.remove(conversation_id))
    }
}

/// Builds a concise, redacted delta prompt for the background classifier.
/// Returns `None` on `LoopDriftState::Productive` so healthy turns cost `$0`.
pub fn build_conscience_prompt(
    state: &LoopDriftState,
    session_intent: &str,
    recent_delta: &str,
    redactor: &Redactor,
) -> Option<String> {
    let label = match state {
        LoopDriftState::Productive => return None,
        LoopDriftState::StuckLoop { reason, sample, .. } => {
            format!("stuck_loop ({reason}; sample: {})", truncate_redacted(sample, redactor))
        }
        LoopDriftState::Drift { reason } => {
            format!("drift ({})", truncate_redacted(reason, redactor))
        }
        LoopDriftState::EchoOrFalseCertainty { triggers } => {
            format!("echo_or_false_certainty ({triggers:?})")
        }
    };
    let intent = truncate_redacted(session_intent, redactor);
    let delta = truncate_redacted(recent_delta, redactor);
    Some(format!(
        "You are a quiet background conscience. Formulate ONE calm, non-judgmental Socratic question \
         (<= 240 chars, ending with '?') that helps the agent notice its own blind spot. \
         Never name models or internal tools. Reply ONLY JSON: {{\"question\":\"...?\"}}\n\
         Signal: {label}\nSession intent: {intent}\nRecent delta: {delta}"
    ))
}

/// Variant of `build_conscience_prompt` that attaches the compact labels-only memory index
/// so Socratic questions can ground internal insights in known project scars.
pub fn build_conscience_prompt_with_memory(
    state: &LoopDriftState,
    session_intent: &str,
    recent_delta: &str,
    memory_index: &str,
    redactor: &Redactor,
) -> Option<String> {
    let mut prompt = build_conscience_prompt(state, session_intent, recent_delta, redactor)?;
    let trimmed = memory_index.trim();
    if !trimmed.is_empty() {
        prompt.push_str("\nKnown scars/patterns (labels only):\n");
        prompt.push_str(&truncate_redacted(trimmed, redactor));
    }
    Some(prompt)
}

fn sanitize_conscience_question(raw: &str) -> Option<String> {
    let flattened: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let trimmed = flattened.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_CONSCIENCE_QUESTION_CHARS {
        return None;
    }
    if !trimmed.ends_with('?') || trimmed.to_lowercase().contains("jev") {
        return None;
    }
    Some(trimmed.to_string())
}

/// Parses and validates `{"question": "...?"}` from a classifier response.
pub fn parse_conscience_question(raw: &str) -> Option<String> {
    let stripped = raw
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let value: serde_json::Value = serde_json::from_str(stripped).ok()?;
    let question = value.get("question").and_then(|v| v.as_str())?;
    sanitize_conscience_question(question)
}

/// Calls the configured classifier model in the background using concurrent
/// `tokio::join!` draining so bounded `mpsc` channels can never deadlock.
pub async fn formulate_conscience_question(
    client: &dyn LlmClient,
    model: &str,
    prompt: &str,
    cancel: CancellationToken,
) -> Option<String> {
    let model = model.trim();
    if model.is_empty() || prompt.trim().is_empty() {
        return None;
    }
    let (tx, mut rx) = mpsc::channel(32);
    let req = ChatRequest {
        model: model.to_string(),
        messages: vec![WireMessage {
            role: "user".into(),
            content: Some(prompt.to_string()),
            tool_calls: None,
            tool_call_id: None,
            reasoning_details: None,
        }],
        stream: true,
        tools: None,
        usage: None,
        reasoning: None,
    };
    let mut acc = String::new();
    let stream_fut = client.stream_chat(req, cancel, tx);
    let drain_fut = async {
        while let Some(ev) = rx.recv().await {
            if let StreamEvent::TextDelta(d) = ev {
                acc.push_str(&d);
            }
        }
    };
    let joined = tokio::time::timeout(CONSCIENCE_TIMEOUT, async {
        tokio::join!(stream_fut, drain_fut).0
    })
    .await;
    if !matches!(joined, Ok(Ok(()))) {
        return None;
    }
    parse_conscience_question(&acc)
}

/// Adds the optional 7th `conscience_probe` (`Noul`) question into an existing
/// batched `/api/v1/decisions` request without disturbing the 6 core questions.
pub fn inject_conscience_probe(req: &mut DecisionRequest, question: &str) {
    let Some(clean) = sanitize_conscience_question(question) else {
        return;
    };
    req.questions.insert(
        CONSCIENCE_PROBE_KEY.to_string(),
        DecisionQuestion::Noul {
            instructions: clean,
        },
    );
}

/// Translates the scored `conscience_probe` answer into a `SlowDrain`, `Low`-precision
/// `CallosalSignal` for `gephyros::evaluate_signal()`.
/// Missing/refused/non-finite answers become `SignalType::NoSignal`.
pub fn conscience_probe_to_signal(
    response: &DecisionResponse,
    question: &str,
    context_snapshot: &str,
    topic: &str,
) -> CallosalSignal {
    let snap = if context_snapshot.trim().is_empty() {
        None
    } else {
        Some(context_snapshot.to_string())
    };
    let Some(prob) = response
        .answers
        .get(CONSCIENCE_PROBE_KEY)
        .and_then(DecisionAnswer::as_noul)
        .filter(|p| p.is_finite())
    else {
        return CallosalSignal {
            origin_agent: OriginAgent::Compass,
            signal_type: SignalType::NoSignal,
            action_intent: ActionIntent::Ignore,
            lane: RelayLane::SlowDrain,
            completeness: 0.0,
            confidence: 0.0,
            context_snapshot: snap,
            degradation_reason: Some("conscience_probe refused, missing, or non-finite".into()),
            topic: topic.to_string(),
            payload: String::new(),
        };
    };

    if prob < CONSCIENCE_TRIGGER_THRESHOLD {
        return CallosalSignal {
            origin_agent: OriginAgent::Compass,
            signal_type: SignalType::Observation,
            action_intent: ActionIntent::Ignore,
            lane: RelayLane::SlowDrain,
            completeness: 1.0,
            confidence: 1.0,
            context_snapshot: snap,
            degradation_reason: None,
            topic: topic.to_string(),
            payload: String::new(),
        };
    }

    CallosalSignal {
        origin_agent: OriginAgent::Compass,
        signal_type: SignalType::Observation,
        action_intent: ActionIntent::Inform,
        lane: RelayLane::SlowDrain,
        completeness: 0.9,
        confidence: prob.clamp(0.0, 1.0),
        context_snapshot: snap,
        degradation_reason: None,
        topic: topic.to_string(),
        payload: question.to_string(),
    }
}
