use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::brain::db::BrainDb;
use crate::brain::types::{AppSettings, ToolRunRecord};
use crate::error::CoreResult;
use crate::gate::compass::CompassOutcome;
use crate::gate::gephyros::{
    ActionIntent, CallosalSignal, DeliveredPosture, OriginAgent, RelayLane, SignalType,
    TurnHealthObservation, DEFAULT_CONFLICT_THRESHOLD,
};
use crate::gate::gephyros_conscience::{inject_conscience_probe, CONSCIENCE_PROBE_KEY};
use crate::gate::gephyros_loop::{LoopDriftState, ToolRunDigest};
use crate::loop_engine::gephyros_hook::{maybe_queue_conscience_probe, GephyrosRuntime};
use crate::openrouter::decisions::DecisionRequest;
use crate::openrouter::sse::StreamEvent;
use crate::openrouter::models::ModelInfo;
use crate::openrouter::{ChatRequest, LlmClient};
use crate::security::redactor::Redactor;

struct CountingMockLlm {
    calls: Arc<Mutex<Vec<ChatRequest>>>,
    reply: String,
}

#[async_trait]
impl LlmClient for CountingMockLlm {
    async fn fetch_models(&self) -> CoreResult<Vec<ModelInfo>> {
        Ok(vec![])
    }

    async fn stream_chat(
        &self,
        request: ChatRequest,
        _cancel: CancellationToken,
        tx: mpsc::Sender<StreamEvent>,
    ) -> CoreResult<()> {
        self.calls.lock().unwrap().push(request);
        let _ = tx.send(StreamEvent::TextDelta(self.reply.clone())).await;
        Ok(())
    }
}

fn conflict_signal(topic: &str, payload: &str) -> CallosalSignal {
    CallosalSignal {
        origin_agent: OriginAgent::Compass,
        signal_type: SignalType::Alert,
        action_intent: ActionIntent::Escalate,
        lane: RelayLane::FastInterrupt,
        completeness: 1.0,
        confidence: 0.9,
        context_snapshot: Some("task: issue-1 | file: loop_engine/gephyros_hook.rs".into()),
        degradation_reason: None,
        topic: topic.to_string(),
        payload: payload.to_string(),
    }
}

#[test]
fn persistent_conflict_tracker_escalates_and_isolates_conversations() {
    let mut rt = GephyrosRuntime::new();
    let outcome = CompassOutcome::HardConflict {
        reason: "drifts from spec".into(),
    };
    let sig = conflict_signal("edit_file", "drifts from spec");

    for _ in 1..DEFAULT_CONFLICT_THRESHOLD {
        let p = rt.evaluate_compass_signal("conv-a", &outcome, &sig);
        assert!(matches!(p, DeliveredPosture::SilentRelay { .. }));
    }
    let p_escalated = rt.evaluate_compass_signal("conv-a", &outcome, &sig);
    let p_other = rt.evaluate_compass_signal("conv-b", &outcome, &sig);

    assert!(matches!(p_escalated, DeliveredPosture::EscalateConflict { .. }));
    assert!(matches!(p_other, DeliveredPosture::SilentRelay { .. }));
}

#[test]
fn productive_turns_stay_silent_and_stuck_loop_respects_cooldown() {
    let mut rt = GephyrosRuntime::new();
    let health = TurnHealthObservation::default();
    let productive = vec![
        ToolRunDigest { tool_name: "read_file".into(), target_key: "a.rs".into(), error_signature: None, succeeded: true },
        ToolRunDigest { tool_name: "read_file".into(), target_key: "b.rs".into(), error_signature: None, succeeded: true },
    ];
    assert!(rt.record_drift_check("conv-1", &productive, &health).is_none());

    let stuck = vec![
        ToolRunDigest { tool_name: "run_command".into(), target_key: "cargo test".into(), error_signature: Some("E0308".into()), succeeded: false },
        ToolRunDigest { tool_name: "run_command".into(), target_key: "cargo test".into(), error_signature: Some("E0308".into()), succeeded: false },
    ];
    assert!(matches!(rt.record_drift_check("conv-1", &stuck, &health), Some(LoopDriftState::StuckLoop { .. })));
    assert!(rt.record_drift_check("conv-1", &stuck, &health).is_none());
}

fn make_tool_run(conv_id: &str, msg_id: &str, id: &str, idx: i64, summary: &str) -> ToolRunRecord {
    ToolRunRecord {
        id: id.to_string(),
        conversation_id: conv_id.to_string(),
        message_id: msg_id.to_string(),
        provider_call_id: format!("pc-{id}"),
        call_index: idx,
        tool_name: "edit_file".to_string(),
        tool_summary: summary.to_string(),
        args_json: "{}".to_string(),
        result_json: None,
        gate_decision: "allow".to_string(),
        status: "error".to_string(),
        duration_ms: Some(12),
        created_at: "2026-12-31T00:00:00Z".to_string(),
    }
}

#[tokio::test]
async fn option_a_skips_when_classifier_unset_and_grounds_when_configured() {
    let db = BrainDb::open_in_memory().unwrap();
    let ws = db.add_or_get_workspace("ws", "/tmp/gephyros-ws", None, false).unwrap();
    let conv = db.create_conversation(&ws.id, "Gephyros Test", None).unwrap();
    db.set_conversation_session_mode(&conv.id, crate::brain::types::SessionMode::Normal, Some("Ship #1")).unwrap();
    let msg = db.append_message(&conv.id, "assistant", "trying", None, None, None, None, None, None, "complete").unwrap();
    db.insert_tool_run(&make_tool_run(&conv.id, &msg.id, "r1", 0, "edit a.rs")).unwrap();
    db.insert_tool_run(&make_tool_run(&conv.id, &msg.id, "r2", 1, "edit a.rs")).unwrap();

    let calls = Arc::new(Mutex::new(Vec::new()));
    let llm: Arc<dyn LlmClient> = Arc::new(CountingMockLlm {
        calls: calls.clone(),
        reply: r#"{"question":"Did you check the shared boundary before retrying edit a.rs?"}"#.into(),
    });
    let redactor = Arc::new(Redactor::new());
    let gephyros = Arc::new(Mutex::new(GephyrosRuntime::new()));
    gephyros.lock().unwrap().set_memory_index(&conv.id, "- [scar] repeat-edit-without-reading".into());

    // Unset classifier_model_id -> $0 / zero LLM calls (Option A)
    let mut settings = AppSettings::default();
    settings.decision_model_enabled = true;
    settings.classifier_model_id = None;
    let q_none = maybe_queue_conscience_probe(
        &gephyros, &db, &llm, &redactor, &settings, &conv.id, &TurnHealthObservation::default(), CancellationToken::new(),
    ).await;
    assert!(q_none.is_none());
    assert!(calls.lock().unwrap().is_empty());

    // Fresh conversation with explicit classifier_model_id -> queues memory-grounded probe
    let conv2 = db.create_conversation(&ws.id, "Gephyros Test 2", None).unwrap();
    let msg2 = db.append_message(&conv2.id, "assistant", "trying", None, None, None, None, None, None, "complete").unwrap();
    db.insert_tool_run(&make_tool_run(&conv2.id, &msg2.id, "r3", 0, "edit b.rs")).unwrap();
    db.insert_tool_run(&make_tool_run(&conv2.id, &msg2.id, "r4", 1, "edit b.rs")).unwrap();
    gephyros.lock().unwrap().set_memory_index(&conv2.id, "- [scar] check-seam-first".into());
    settings.classifier_model_id = Some("google/gemini-2.5-flash".into());

    let q_some = maybe_queue_conscience_probe(
        &gephyros, &db, &llm, &redactor, &settings, &conv2.id, &TurnHealthObservation::default(), CancellationToken::new(),
    ).await;
    assert_eq!(q_some.as_deref(), Some("Did you check the shared boundary before retrying edit a.rs?"));
    let captured = calls.lock().unwrap();
    assert_eq!(captured.len(), 1);
    let sent_prompt = captured[0].messages[0].content.as_deref().unwrap_or("");
    assert!(sent_prompt.contains("check-seam-first"));

    // Single-use ConscienceQueue injects 7th probe then clears slot
    let probe = gephyros.lock().unwrap().take_conscience_probe(&conv2.id).unwrap();
    let mut dreq = DecisionRequest {
        model: "dec".into(),
        state: serde_json::json!({}),
        questions: Default::default(),
    };
    inject_conscience_probe(&mut dreq, &probe);
    assert!(dreq.questions.contains_key(CONSCIENCE_PROBE_KEY));
    assert!(gephyros.lock().unwrap().take_conscience_probe(&conv2.id).is_none());
}
