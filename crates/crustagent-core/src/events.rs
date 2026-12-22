use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::brain::types::{
    ArtifactRecord, CompactionCheckpointRecord, GoalStatus, PlanMode, SessionMode,
};
use crate::error::RedactedError;
use crate::gate::policy::GateReason;
use crate::gate::GateDecision;
use crate::openrouter::sse::TokenUsage;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HarnessEvent {
    SessionModeChanged {
        conversation_id: String,
        session_mode: SessionMode,
        session_intent: Option<String>,
    },
    GoalStateChanged {
        conversation_id: String,
        goal_status: GoalStatus,
        goal_prompt: Option<String>,
        goal_continuations: i64,
        goal_started_at: Option<String>,
    },
    PlanModeChanged {
        conversation_id: String,
        plan_mode: PlanMode,
    },
    TurnStarted {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        model_id: String,
        started_at: String,
    },
    ReasoningDelta {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        delta: String,
    },
    TextDelta {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        delta: String,
    },
    ToolCallStarted {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        tool_run_id: String,
        tool_name: String,
        tool_summary: String,
        tool_action: String,
        args_preview_json: String,
    },
    ToolCallOutputDelta {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        tool_run_id: String,
        chunk: String,
    },
    GateRequested {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        gate_id: String,
        tool_run_id: String,
        tool_name: String,
        tool_summary: String,
        reason: GateReason,
        reason_detail: String,
        target_display: String,
        suggested_prefix: Option<String>,
        allow_prefix_option: bool,
        suggested_site: Option<String>,
        allow_site_options: bool,
    },
    GateResolved {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        gate_id: String,
        decision: GateDecision,
        saved_prefix: Option<String>,
    },
    QuestionRequested {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        question_id: String,
        tool_run_id: String,
        questions: Vec<crate::tools::ask_question::QuestionItem>,
    },
    QuestionResolved {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        question_id: String,
        skipped_all: bool,
    },
    TerminalTaskUpdated {
        task: crate::tools::task_registry::TaskSnapshot,
    },
    TerminalTaskChunk {
        task_id: String,
        chunk: String,
    },
    PtyOutput {
        pty_id: String,
        data_b64: String,
    },
    PtyExited {
        pty_id: String,
        exit_code: Option<i32>,
    },
    StepsUpdated {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        steps: Vec<crate::tools::steps::StepItem>,
    },
    ClassifierAnalyzed {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        gate_id: String,
        risk: String,
        summary: String,
        suggested_rule: Option<String>,
    },
    SessionWhitelistCleared {
        conversation_id: Option<String>,
    },
    ToolCallFinished {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        tool_run_id: String,
        status: String,
        result_json: String,
        duration_ms: i64,
    },
    NudgeInjected {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        nudge_kind: String,
        nudge_names: Vec<String>,
        summary: String,
    },
    ArtifactUpdated {
        conversation_id: String,
        artifact: ArtifactRecord,
    },
    BrainUpdated {
        workspace_id: String,
        scope: String,
    },
    AgentEditsUpdated {
        conversation_id: String,
    },
    CompactionStarted {
        conversation_id: String,
        trigger: String,
        stage: String,
    },
    CompactionCompleted {
        conversation_id: String,
        checkpoint: CompactionCheckpointRecord,
        new_token_estimate: u64,
    },
    UsageUpdated {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        prompt_tokens: u64,
        completion_tokens: u64,
        total_tokens: u64,
        context_limit: u64,
        is_estimate: bool,
    },
    TurnCompleted {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        status: String,
        final_message_id: Option<String>,
        usage: Option<TokenUsage>,
    },
    TurnError {
        conversation_id: String,
        turn_id: String,
        seq: u64,
        error: RedactedError,
    },
    DreamProgress {
        model_id: String,
        steps: Vec<crate::tools::steps::StepItem>,
        chars_received: usize,
        running: bool,
    },
    DreamReportReady {
        proposal_count: usize,
    },
}

pub trait EventSink: Send + Sync {
    fn emit(&self, event: HarnessEvent);
}

#[derive(Clone, Default)]
pub struct RecordingEventSink {
    events: Arc<Mutex<Vec<HarnessEvent>>>,
}

impl RecordingEventSink {
    pub fn snapshot(&self) -> Vec<HarnessEvent> {
        self.events
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }
}

impl EventSink for RecordingEventSink {
    fn emit(&self, event: HarnessEvent) {
        self.events
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(event);
    }
}
