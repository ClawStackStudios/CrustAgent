pub mod compaction;
pub mod context;
pub mod nudges;
pub mod session_lock;
pub mod tool_batch;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use chrono::Utc;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::brain::customizations::LoadedSkill;
use crate::brain::db::BrainDb;
use crate::brain::story::BrainService;
use crate::brain::transcript::{append_transcript_step, TranscriptStepType};
use crate::brain::types::{
    CompactionCheckpointRecord, ConversationRecord, PermissionMode, SessionMode,
};
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};
use crate::events::{EventSink, HarnessEvent};
use crate::gate::GateCoordinator;
use crate::loop_engine::compaction::run_compaction;
use crate::loop_engine::context::{assemble_chat_request_with_extras, EphemeralNudge};
use crate::loop_engine::nudges::select_due_nudges;
use crate::loop_engine::session_lock::{
    build_session_context_extras, evaluate_reconstruction_stop_hook, prepare_turn_session,
    sync_history_after_user_msg,
};
use crate::loop_engine::tool_batch::{execute_tool_batch, ToolBatchDeps};
use crate::openrouter::sse::{CompletedToolCall, StreamEvent, TokenUsage};
use crate::openrouter::{LlmClient, WireToolCall, WireToolFunction};
use crate::security::boundary::WorkspaceBoundary;
use crate::security::redactor::Redactor;
use crate::tools::terminal::ActiveTerminalRegistry;

const MAX_REACT_STEPS: usize = 25;

#[derive(Debug, Clone, Serialize)]
pub struct ActiveTurnSnapshot {
    pub turn_id: String,
    pub model_id: String,
    pub last_seq: u64,
    pub reasoning: String,
    pub text: String,
}

pub struct ActiveTurnState {
    pub turn_id: String,
    pub model_id: String,
    pub cancel: CancellationToken,
    seq: AtomicU64,
    reasoning: Mutex<String>,
    text: Mutex<String>,
}

impl ActiveTurnState {
    pub fn next_seq(&self) -> u64 {
        self.seq.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn snapshot(&self) -> ActiveTurnSnapshot {
        ActiveTurnSnapshot {
            turn_id: self.turn_id.clone(),
            model_id: self.model_id.clone(),
            last_seq: self.seq.load(Ordering::SeqCst),
            reasoning: self.reasoning.lock().unwrap_or_else(|p| p.into_inner()).clone(),
            text: self.text.lock().unwrap_or_else(|p| p.into_inner()).clone(),
        }
    }
}

#[derive(Clone)]
pub struct LoopEngine {
    db: BrainDb,
    paths: BrainPaths,
    brain: BrainService,
    llm: Arc<dyn LlmClient>,
    gate: GateCoordinator,
    terminals: ActiveTerminalRegistry,
    redactor: Arc<Redactor>,
    sink: Arc<dyn EventSink>,
    active_turns: Arc<Mutex<HashMap<String, Arc<ActiveTurnState>>>>,
    shutdown_token: CancellationToken,
}

impl LoopEngine {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        db: BrainDb,
        paths: BrainPaths,
        brain: BrainService,
        llm: Arc<dyn LlmClient>,
        gate: GateCoordinator,
        terminals: ActiveTerminalRegistry,
        redactor: Arc<Redactor>,
        sink: Arc<dyn EventSink>,
        shutdown_token: CancellationToken,
    ) -> Self {
        Self {
            db,
            paths,
            brain,
            llm,
            gate,
            terminals,
            redactor,
            sink,
            active_turns: Arc::new(Mutex::new(HashMap::new())),
            shutdown_token,
        }
    }

    pub fn active_turn_snapshot(&self, conv_id: &str) -> Option<ActiveTurnSnapshot> {
        let map = self.active_turns.lock().unwrap_or_else(|p| p.into_inner());
        map.get(conv_id).map(|s| s.snapshot())
    }

    pub fn has_active_turn(&self, conv_id: &str) -> bool {
        self.active_turns
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .contains_key(conv_id)
    }

    pub fn cancel_turn(&self, conv_id: &str) -> bool {
        let map = self.active_turns.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(state) = map.get(conv_id) {
            state.cancel.cancel();
            true
        } else {
            false
        }
    }

    pub fn cancel_all(&self) {
        self.shutdown_token.cancel();
    }

    pub fn release_reconstruction_mode(
        &self,
        conversation_id: &str,
    ) -> CoreResult<ConversationRecord> {
        let updated =
            self.db
                .set_conversation_session_mode(conversation_id, SessionMode::Normal, None)?;
        self.sink.emit(HarnessEvent::SessionModeChanged {
            conversation_id: conversation_id.to_string(),
            session_mode: SessionMode::Normal,
            session_intent: None,
        });
        Ok(updated)
    }

    pub async fn run_user_turn(
        &self,
        conversation_id: &str,
        user_content: &str,
        model_id: &str,
        context_limit: u64,
        supports_tools: bool,
    ) -> CoreResult<String> {
        let trimmed = user_content.trim();
        if trimmed.is_empty() {
            return Err(CoreError::Validation("message content cannot be empty".into()));
        }

        let conv = self.db.get_conversation(conversation_id)?;
        let ws = self.db.get_workspace(&conv.workspace_id)?;
        let turn_id = Uuid::new_v4().to_string();
        let state = Arc::new(ActiveTurnState {
            turn_id: turn_id.clone(),
            model_id: model_id.to_string(),
            cancel: self.shutdown_token.child_token(),
            seq: AtomicU64::new(0),
            reasoning: Mutex::new(String::new()),
            text: Mutex::new(String::new()),
        });

        {
            let mut map = self.active_turns.lock().unwrap_or_else(|p| p.into_inner());
            if map.contains_key(conversation_id) {
                return Err(CoreError::TurnAlreadyActive(conversation_id.to_string()));
            }
            map.insert(conversation_id.to_string(), state.clone());
        }
        let _active_guard = ActiveTurnGuard {
            map: self.active_turns.clone(),
            conv_id: conversation_id.to_string(),
        };

        let (conv, invoked_skill) = prepare_turn_session(
            &self.db,
            &self.paths,
            &self.redactor,
            &*self.sink,
            &ws,
            conv,
            trimmed,
        )?;

        let user_msg = self.db.append_message(
            conversation_id, "user", trimmed, None, None, None, None, None, None, "complete",
        )?;
        self.db.increment_conversation_counters(conversation_id, 1, 0, false, false)?;

        if conv.turn_count == 0 && (conv.title == "New Chat" || conv.title.trim().is_empty()) {
            let short_title: String = trimmed.lines().next().unwrap_or("Chat").chars().take(60).collect();
            let _ = self.db.rename_conversation(conversation_id, &short_title);
        }

        sync_history_after_user_msg(&self.db, &self.paths, &ws, conversation_id);

        self.sink.emit(HarnessEvent::TurnStarted {
            conversation_id: conversation_id.to_string(),
            turn_id: turn_id.clone(),
            seq: state.next_seq(),
            model_id: model_id.to_string(),
            started_at: Utc::now().to_rfc3339(),
        });

        let result = self
            .execute_react_steps(
                &ws.id,
                conversation_id,
                model_id,
                context_limit,
                supports_tools,
                invoked_skill,
                &state,
            )
            .await;

        match result {
            Ok((status, final_msg_id, usage)) => {
                self.sink.emit(HarnessEvent::TurnCompleted {
                    conversation_id: conversation_id.to_string(),
                    turn_id,
                    seq: state.next_seq(),
                    status,
                    final_message_id: final_msg_id,
                    usage,
                });
                Ok(user_msg.id)
            }
            Err(CoreError::Cancelled) => {
                self.sink.emit(HarnessEvent::TurnCompleted {
                    conversation_id: conversation_id.to_string(),
                    turn_id,
                    seq: state.next_seq(),
                    status: "cancelled".into(),
                    final_message_id: None,
                    usage: None,
                });
                Ok(user_msg.id)
            }
            Err(err) => {
                self.sink.emit(HarnessEvent::TurnError {
                    conversation_id: conversation_id.to_string(),
                    turn_id,
                    seq: state.next_seq(),
                    error: err.into_redacted(&self.redactor),
                });
                Err(err)
            }
        }
    }

    pub async fn compact_now(
        &self,
        conversation_id: &str,
        model_id: &str,
        context_limit: u64,
        supports_tools: bool,
    ) -> CoreResult<CompactionCheckpointRecord> {
        if self.has_active_turn(conversation_id) {
            return Err(CoreError::TurnAlreadyActive(conversation_id.to_string()));
        }
        let conv = self.db.get_conversation(conversation_id)?;
        let ws = self.db.get_workspace(&conv.workspace_id)?;
        let (boundary, mode) = self.load_workspace_runtime(&ws.id)?;
        run_compaction(
            &self.db, &self.brain, &self.llm, &self.redactor, &self.sink, &ws, &boundary, mode,
            conversation_id, model_id, context_limit, supports_tools, "manual",
            self.shutdown_token.child_token(),
        )
        .await
    }

    fn load_workspace_runtime(&self, workspace_id: &str) -> CoreResult<(WorkspaceBoundary, PermissionMode)> {
        let ws = self.db.get_workspace(workspace_id)?;
        let settings = self.db.load_app_settings()?;
        let mode = ws.permission_mode.unwrap_or(settings.global_permission_mode);
        let allowed_dirs: Vec<PathBuf> = self
            .db
            .list_allowed_dirs(workspace_id)?
            .into_iter()
            .map(|d| PathBuf::from(d.canonical_path))
            .collect();
        let boundary = WorkspaceBoundary::new(
            std::path::Path::new(&ws.root_path),
            &allowed_dirs,
            self.paths.root(),
        )?;
        Ok((boundary, mode))
    }

    #[allow(clippy::too_many_arguments)]
    async fn execute_react_steps(
        &self,
        workspace_id: &str,
        conversation_id: &str,
        model_id: &str,
        context_limit: u64,
        supports_tools: bool,
        invoked_skill: Option<LoadedSkill>,
        state: &Arc<ActiveTurnState>,
    ) -> CoreResult<(String, Option<String>, Option<TokenUsage>)> {
        let mut invalid_arg_strikes = 0usize;
        let mut reconstruction_stop_strikes = 0usize;
        let mut pending_stop_nudge: Option<EphemeralNudge> = None;
        let mut compacted_this_turn = false;
        let mut last_usage: Option<TokenUsage> = None;

        for step in 0..=MAX_REACT_STEPS {
            if state.cancel.is_cancelled() {
                return Err(CoreError::Cancelled);
            }

            let is_wrap_up = step == MAX_REACT_STEPS;
            let ws = self.db.get_workspace(workspace_id)?;
            let conv = self.db.get_conversation(conversation_id)?;
            let settings = self.db.load_app_settings()?;
            let (boundary, mode) = self.load_workspace_runtime(workspace_id)?;

            *state.reasoning.lock().unwrap_or_else(|p| p.into_inner()) = String::new();
            *state.text.lock().unwrap_or_else(|p| p.into_inner()) = String::new();

            let checkpoint = self.db.latest_compaction_checkpoint(conversation_id)?;
            let verbatim = self.db.list_messages(conversation_id, checkpoint.as_ref().map(|c| c.up_to_seq))?;
            let (promoted_txt, story_txt) = self.brain.format_for_prompt(workspace_id, context_limit).await?;

            let nudge = if let Some(stop_nudge) = pending_stop_nudge.take() {
                Some(stop_nudge)
            } else if is_wrap_up {
                Some(EphemeralNudge {
                    names: vec!["Step Limit Wrap-Up".into()],
                    kind: "builtin".into(),
                    prompt: "Maximum tool steps reached. Summarize progress and next steps without invoking more tools.".into(),
                })
            } else {
                select_due_nudges(&self.db, &conv, step, supports_tools)?
            };

            if let Some(ref n) = nudge {
                self.sink.emit(HarnessEvent::NudgeInjected {
                    conversation_id: conversation_id.to_string(),
                    turn_id: state.turn_id.clone(),
                    seq: state.next_seq(),
                    nudge_kind: n.kind.clone(),
                    nudge_names: n.names.clone(),
                    summary: n.names.join(" + "),
                });
            }

            let extras = build_session_context_extras(
                &self.db,
                &self.paths,
                &ws,
                &conv,
                &boundary,
                if step == 0 { invoked_skill.clone() } else { None },
            );

            let (req, est_tokens) = assemble_chat_request_with_extras(
                model_id,
                supports_tools && !is_wrap_up,
                false,
                &ws,
                &boundary,
                mode,
                &promoted_txt,
                &story_txt,
                checkpoint.as_ref(),
                &verbatim,
                nudge.as_ref(),
                Some(&extras),
            );
            self.sink.emit(HarnessEvent::UsageUpdated {
                conversation_id: conversation_id.to_string(),
                turn_id: state.turn_id.clone(),
                seq: state.next_seq(),
                prompt_tokens: est_tokens,
                completion_tokens: 0,
                total_tokens: est_tokens,
                context_limit,
                is_estimate: true,
            });

            let (tx, mut rx) = mpsc::channel(128);
            let llm = self.llm.clone();
            let cancel_c = state.cancel.clone();
            let stream_handle = tokio::spawn(async move { llm.stream_chat(req, cancel_c, tx).await });

            let mut reasoning_acc = String::new();
            let mut text_acc = String::new();
            let mut tool_calls: Vec<CompletedToolCall> = Vec::new();
            let mut reasoning_details: Vec<Value> = Vec::new();
            let mut step_usage: Option<TokenUsage> = None;

            while let Some(ev) = rx.recv().await {
                match ev {
                    StreamEvent::Keepalive | StreamEvent::ToolCallProgress { .. } => {}
                    StreamEvent::ReasoningDelta(d) => {
                        reasoning_acc.push_str(&d);
                        state.reasoning.lock().unwrap_or_else(|p| p.into_inner()).push_str(&d);
                        self.sink.emit(HarnessEvent::ReasoningDelta {
                            conversation_id: conversation_id.to_string(),
                            turn_id: state.turn_id.clone(),
                            seq: state.next_seq(),
                            delta: d,
                        });
                    }
                    StreamEvent::TextDelta(d) => {
                        text_acc.push_str(&d);
                        state.text.lock().unwrap_or_else(|p| p.into_inner()).push_str(&d);
                        self.sink.emit(HarnessEvent::TextDelta {
                            conversation_id: conversation_id.to_string(),
                            turn_id: state.turn_id.clone(),
                            seq: state.next_seq(),
                            delta: d,
                        });
                    }
                    StreamEvent::Usage(u) => {
                        step_usage = Some(u.clone());
                        self.sink.emit(HarnessEvent::UsageUpdated {
                            conversation_id: conversation_id.to_string(),
                            turn_id: state.turn_id.clone(),
                            seq: state.next_seq(),
                            prompt_tokens: u.prompt_tokens,
                            completion_tokens: u.completion_tokens,
                            total_tokens: u.total_tokens,
                            context_limit,
                            is_estimate: false,
                        });
                    }
                    StreamEvent::StreamEnd { tool_calls: tcs, reasoning_details: rd, usage: u, .. } => {
                        tool_calls = tcs;
                        reasoning_details = rd;
                        if u.is_some() { step_usage = u; }
                    }
                }
            }

            let stream_res = stream_handle.await.map_err(|e| CoreError::Internal(e.to_string()))?;
            if let Err(err) = stream_res {
                if !text_acc.trim().is_empty() || !reasoning_acc.trim().is_empty() {
                    let st = if matches!(err, CoreError::Cancelled) { "cancelled" } else { "interrupted" };
                    let _ = self.db.append_message(
                        conversation_id, "assistant", &self.redactor.redact(&text_acc),
                        (!reasoning_acc.is_empty()).then_some(reasoning_acc.as_str()),
                        None, None, None, None, None, st,
                    );
                }
                return Err(err);
            }

            if step_usage.is_some() { last_usage = step_usage.clone(); }
            let rd_json = (!reasoning_details.is_empty()).then(|| serde_json::to_string(&reasoning_details).ok()).flatten();
            let tc_wire: Vec<WireToolCall> = tool_calls
                .iter()
                .map(|tc| WireToolCall {
                    id: tc.id.clone(),
                    call_type: "function".into(),
                    function: WireToolFunction { name: tc.name.clone(), arguments: tc.arguments.clone() },
                })
                .collect();
            let tc_json = (!tc_wire.is_empty()).then(|| serde_json::to_string(&tc_wire).ok()).flatten();

            let asst_msg = self.db.append_message(
                conversation_id, "assistant", &self.redactor.redact(&text_acc),
                (!reasoning_acc.is_empty()).then_some(reasoning_acc.as_str()),
                rd_json.as_deref(), tc_json.as_deref(), None,
                step_usage.as_ref().map(|u| u.prompt_tokens as i64),
                step_usage.as_ref().map(|u| u.completion_tokens as i64),
                "complete",
            )?;

            let _ = append_transcript_step(
                &self.paths,
                &self.redactor,
                conversation_id,
                TranscriptStepType::AgentResponse,
                &text_acc,
                (!reasoning_acc.is_empty()).then_some(reasoning_acc.as_str()),
                Vec::new(),
                "ok",
            );

            let used = step_usage.as_ref().map(|u| u.total_tokens).unwrap_or(est_tokens);
            let thresh = (settings.compaction_threshold_pct.clamp(50, 90) as f64) / 100.0;
            let should_compact = !compacted_this_turn && context_limit > 0 && (used as f64 / context_limit as f64) >= thresh;

            if tool_calls.is_empty() || is_wrap_up {
                if !is_wrap_up {
                    if let Some(stop_nudge) = evaluate_reconstruction_stop_hook(
                        &self.db,
                        &*self.sink,
                        conversation_id,
                        &text_acc,
                        &mut reconstruction_stop_strikes,
                    )? {
                        pending_stop_nudge = Some(stop_nudge);
                        continue;
                    }
                }

                if should_compact {
                    let _ = run_compaction(
                        &self.db, &self.brain, &self.llm, &self.redactor, &self.sink, &ws, &boundary,
                        mode, conversation_id, model_id, context_limit, supports_tools, "auto", state.cancel.clone(),
                    ).await;
                }
                let status = if is_wrap_up { "max_steps" } else { "completed" };
                return Ok((status.into(), Some(asst_msg.id), last_usage));
            }

            let batch_deps = ToolBatchDeps {
                db: &self.db, paths: &self.paths, brain: &self.brain, gate: &self.gate,
                terminals: &self.terminals, redactor: &self.redactor, sink: &self.sink,
            };
            execute_tool_batch(
                &batch_deps, &ws, &boundary, mode, conversation_id, &asst_msg.id,
                &tool_calls, state, &mut invalid_arg_strikes,
            ).await?;

            if state.cancel.is_cancelled() {
                return Err(CoreError::Cancelled);
            }
            if should_compact {
                if run_compaction(
                    &self.db, &self.brain, &self.llm, &self.redactor, &self.sink, &ws, &boundary,
                    mode, conversation_id, model_id, context_limit, supports_tools, "auto", state.cancel.clone(),
                ).await.is_ok() {
                    compacted_this_turn = true;
                }
            }
        }
        Ok(("max_steps".into(), None, last_usage))
    }
}

struct ActiveTurnGuard {
    map: Arc<Mutex<HashMap<String, Arc<ActiveTurnState>>>>,
    conv_id: String,
}

impl Drop for ActiveTurnGuard {
    fn drop(&mut self) {
        if let Ok(mut map) = self.map.lock() {
            map.remove(&self.conv_id);
        }
    }
}
