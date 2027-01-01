pub mod compaction;
pub mod compass_hook;
pub mod context;
pub mod gephyros_hook;
#[cfg(test)]
mod gephyros_hook_tests;
pub mod goal_loop;
pub mod nudges;
pub mod prefix_cache;
pub mod session_lock;
pub mod task_evidence;
pub mod tool_batch;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use chrono::Utc;
use serde::Serialize;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::brain::customizations::LoadedSkill;
use crate::brain::db::BrainDb;
use crate::brain::story::BrainService;
use crate::brain::transcript::{append_transcript_step, TranscriptStepType};
use crate::brain::types::{CompactionCheckpointRecord, ConversationRecord, PermissionMode, SessionMode};
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};
use crate::events::{EventSink, HarnessEvent};
use crate::gate::GateCoordinator;
use crate::hooks::types::{HookContext, HookEvent};
use crate::hooks::user_loader::load_all_runtime_hooks;
use crate::hooks::evaluate_lifecycle_event;
use crate::loop_engine::compaction::run_compaction;
use crate::loop_engine::context::{assemble_chat_request_with_extras, EphemeralNudge};
use crate::loop_engine::goal_loop::{
    build_goal_plan_nudge, cancel_goal_state, evaluate_stop_precedence, exit_plan_mode_state,
    prepare_goal_and_plan_turn, record_identical_error_strike, resume_goal_state, stream_llm_step,
    StopDecision, TurnCommand,
};
use crate::loop_engine::nudges::{select_due_nudges, select_task_progress_nudge};
use crate::loop_engine::session_lock::{
    build_session_context_extras, prepare_turn_session, sync_history_after_user_msg,
};
use crate::loop_engine::tool_batch::{execute_tool_batch, ToolBatchDeps};
use crate::openrouter::sse::TokenUsage;
use crate::openrouter::decisions::DecisionsClient;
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
    pub reasoning: Mutex<String>,
    pub text: Mutex<String>,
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
    decisions: Option<Arc<dyn DecisionsClient>>,
    gate: GateCoordinator,
    terminals: ActiveTerminalRegistry,
    redactor: Arc<Redactor>,
    sink: Arc<dyn EventSink>,
    active_turns: Arc<Mutex<HashMap<String, Arc<ActiveTurnState>>>>,
    context_cache: Arc<Mutex<prefix_cache::ConversationContextCache>>,
    gephyros: Arc<Mutex<gephyros_hook::GephyrosRuntime>>,
    shutdown_token: CancellationToken,
}

impl LoopEngine {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        db: BrainDb, paths: BrainPaths, brain: BrainService, llm: Arc<dyn LlmClient>,
        gate: GateCoordinator, terminals: ActiveTerminalRegistry, redactor: Arc<Redactor>,
        sink: Arc<dyn EventSink>, shutdown_token: CancellationToken,
    ) -> Self {
        Self {
            db, paths, brain, llm, decisions: None, gate, terminals, redactor, sink,
            active_turns: Arc::new(Mutex::new(HashMap::new())),
            context_cache: Arc::new(Mutex::new(prefix_cache::ConversationContextCache::default())),
            gephyros: Arc::new(Mutex::new(gephyros_hook::GephyrosRuntime::new())),
            shutdown_token,
        }
    }

    pub fn with_decisions(mut self, decisions: Arc<dyn DecisionsClient>) -> Self {
        self.decisions = Some(decisions);
        self
    }

    pub fn active_turn_snapshot(&self, conv_id: &str) -> Option<ActiveTurnSnapshot> {
        self.active_turns.lock().unwrap_or_else(|p| p.into_inner()).get(conv_id).map(|s| s.snapshot())
    }

    pub fn has_active_turn(&self, conv_id: &str) -> bool {
        self.active_turns.lock().unwrap_or_else(|p| p.into_inner()).contains_key(conv_id)
    }

    pub fn cancel_turn(&self, conv_id: &str) -> bool {
        if let Some(state) = self.active_turns.lock().unwrap_or_else(|p| p.into_inner()).get(conv_id) {
            state.cancel.cancel();
            true
        } else {
            false
        }
    }

    pub fn cancel_all(&self) { self.shutdown_token.cancel(); }

    pub fn active_turn_count(&self) -> usize {
        self.active_turns.lock().unwrap_or_else(|p| p.into_inner()).len()
    }

    pub fn release_reconstruction_mode(&self, conversation_id: &str) -> CoreResult<ConversationRecord> {
        let updated = self.db.set_conversation_session_mode(conversation_id, SessionMode::Normal, None)?;
        self.sink.emit(HarnessEvent::SessionModeChanged {
            conversation_id: conversation_id.to_string(), session_mode: SessionMode::Normal, session_intent: None,
        });
        Ok(updated)
    }

    pub fn cancel_goal(&self, conv_id: &str) -> CoreResult<ConversationRecord> { cancel_goal_state(&self.db, &*self.sink, conv_id) }
    pub fn resume_goal(&self, conv_id: &str, extra: Option<u32>) -> CoreResult<ConversationRecord> { resume_goal_state(&self.db, &*self.sink, conv_id, extra) }
    pub fn exit_plan_mode(&self, conv_id: &str) -> CoreResult<ConversationRecord> { exit_plan_mode_state(&self.db, &*self.sink, conv_id) }

    fn emit_completed(&self, conv_id: &str, state: &ActiveTurnState, status: String, final_message_id: Option<String>, usage: Option<TokenUsage>) {
        self.sink.emit(HarnessEvent::TurnCompleted {
            conversation_id: conv_id.to_string(), turn_id: state.turn_id.clone(),
            seq: state.next_seq(), status, final_message_id, usage,
        });
    }

    pub async fn run_user_turn(
        &self, conversation_id: &str, user_content: &str, model_id: &str, context_limit: u64, supports_tools: bool,
    ) -> CoreResult<String> {
        let trimmed = user_content.trim();
        if trimmed.is_empty() {
            return Err(CoreError::Validation("message content cannot be empty".into()));
        }

        let conv = self.db.get_conversation(conversation_id)?;
        let ws = self.db.get_workspace(&conv.workspace_id)?;
        let turn_id = Uuid::new_v4().to_string();
        let state = Arc::new(ActiveTurnState {
            turn_id: turn_id.clone(), model_id: model_id.to_string(), cancel: self.shutdown_token.child_token(),
            seq: AtomicU64::new(0), reasoning: Mutex::new(String::new()), text: Mutex::new(String::new()),
        });

        {
            let mut map = self.active_turns.lock().unwrap_or_else(|p| p.into_inner());
            if map.contains_key(conversation_id) {
                return Err(CoreError::TurnAlreadyActive(conversation_id.to_string()));
            }
            map.insert(conversation_id.to_string(), state.clone());
        }
        let _active_guard = ActiveTurnGuard { map: self.active_turns.clone(), conv_id: conversation_id.to_string() };

        let (conv, turn_cmd) = prepare_goal_and_plan_turn(&self.db, &*self.sink, conv, trimmed)?;
        let (conv, invoked_skill) = prepare_turn_session(
            &self.db, &self.paths, &self.redactor, &*self.sink, &ws, conv, trimmed,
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
            conversation_id: conversation_id.to_string(), turn_id: turn_id.clone(),
            seq: state.next_seq(), model_id: model_id.to_string(), started_at: Utc::now().to_rfc3339(),
        });

        let mut initial_nudge: Option<EphemeralNudge> = None;
        match turn_cmd {
            TurnCommand::CancelGoal => {
                self.emit_completed(conversation_id, &state, "cancelled".into(), None, None);
                return Ok(user_msg.id);
            }
            TurnCommand::Compact { .. } => {
                let (boundary, mode) = self.load_workspace_runtime(&ws.id)?;
                run_compaction(
                    &self.db, &self.brain, &self.llm, &self.redactor, &self.sink, &ws, &boundary,
                    mode, conversation_id, model_id, context_limit, supports_tools, "manual", state.cancel.clone(),
                ).await?;
                self.emit_completed(conversation_id, &state, "completed".into(), None, None);
                return Ok(user_msg.id);
            }
            TurnCommand::Dream => {
                let settings = self.db.load_app_settings()?;
                let report = crate::brain::dreamer::run_dream_pass(
                    &self.db, &self.paths, &*self.llm, &self.redactor, &settings, Some(&ws.id), state.cancel.clone(),
                ).await?;
                self.sink.emit(HarnessEvent::DreamReportReady { proposal_count: report.proposals.len() });
                let summary = format!(
                    "### Global Dreamer Complete\nScanned **{}** workspace(s) and **{}** session(s). Generated **{}** proposal(s) in the Brain → Dream tab.\n\n{}",
                    report.workspaces_scanned, report.sessions_scanned, report.proposals.len(), report.dream_log
                );
                let msg = self.db.append_message(
                    conversation_id, "assistant", &summary, None, None, None, None, None, None, "complete",
                )?;
                self.emit_completed(conversation_id, &state, "completed".into(), Some(msg.id), None);
                return Ok(user_msg.id);
            }
            TurnCommand::Distill(args) => {
                let evidence = match args.scope {
                    crate::brain::distiller::DistillScope::Session => {
                        crate::brain::distiller::harvest_session_evidence(&self.db, &self.paths, &ws, conversation_id)
                    }
                    crate::brain::distiller::DistillScope::Corpus => {
                        crate::brain::distiller::harvest_corpus_evidence(&self.db, &self.paths, &ws)
                    }
                };
                initial_nudge = Some(crate::brain::distiller::build_distill_nudge(&args, &evidence));
            }
            TurnCommand::Normal => {}
        }

        match self.execute_react_steps(
            &ws.id, conversation_id, model_id, context_limit, supports_tools, invoked_skill, initial_nudge, &state,
        ).await {
            Ok((status, final_msg_id, usage)) => {
                self.emit_completed(conversation_id, &state, status, final_msg_id, usage);
                Ok(user_msg.id)
            }
            Err(CoreError::Cancelled) => {
                self.emit_completed(conversation_id, &state, "cancelled".into(), None, None);
                Ok(user_msg.id)
            }
            Err(err) => {
                self.sink.emit(HarnessEvent::TurnError {
                    conversation_id: conversation_id.to_string(), turn_id, seq: state.next_seq(),
                    error: err.into_redacted(&self.redactor),
                });
                Err(err)
            }
        }
    }

    pub async fn compact_now(
        &self, conversation_id: &str, model_id: &str, context_limit: u64, supports_tools: bool,
    ) -> CoreResult<CompactionCheckpointRecord> {
        if self.has_active_turn(conversation_id) {
            return Err(CoreError::TurnAlreadyActive(conversation_id.to_string()));
        }
        let conv = self.db.get_conversation(conversation_id)?;
        let ws = self.db.get_workspace(&conv.workspace_id)?;
        let (boundary, mode) = self.load_workspace_runtime(&ws.id)?;
        run_compaction(
            &self.db, &self.brain, &self.llm, &self.redactor, &self.sink, &ws, &boundary, mode,
            conversation_id, model_id, context_limit, supports_tools, "manual", self.shutdown_token.child_token(),
        ).await
    }

    fn load_workspace_runtime(&self, workspace_id: &str) -> CoreResult<(WorkspaceBoundary, PermissionMode)> {
        let ws = self.db.get_workspace(workspace_id)?;
        let settings = self.db.load_app_settings()?;
        let mode = ws.permission_mode.unwrap_or(settings.global_permission_mode);
        let allowed_dirs: Vec<PathBuf> = self
            .db.list_allowed_dirs(workspace_id)?.into_iter().map(|d| PathBuf::from(d.canonical_path)).collect();
        let boundary = WorkspaceBoundary::new(std::path::Path::new(&ws.root_path), &allowed_dirs, self.paths.root())?;
        Ok((boundary, mode))
    }

    #[allow(clippy::too_many_arguments)]
    async fn execute_react_steps(
        &self, workspace_id: &str, conversation_id: &str, model_id: &str, context_limit: u64,
        supports_tools: bool, mut invoked_skill: Option<LoadedSkill>, initial_nudge: Option<EphemeralNudge>,
        state: &Arc<ActiveTurnState>,
    ) -> CoreResult<(String, Option<String>, Option<TokenUsage>)> {
        let mut invalid_arg_strikes = 0usize;
        let mut reconstruction_stop_strikes = 0usize;
        let mut verification_strikes = 0usize;
        let mut walkthrough_strikes = 0usize;
        let mut pending_stop_nudge: Option<EphemeralNudge> = initial_nudge;
        let (mut last_error_sig, mut error_strikes) = (None, 0usize);
        let mut last_usage: Option<TokenUsage> = None;

        'continuation: loop {
            let mut compacted_this_batch = false;

            for step in 0..=MAX_REACT_STEPS {
                if state.cancel.is_cancelled() { return Err(CoreError::Cancelled); }

                let is_wrap_up = step == MAX_REACT_STEPS;
                let ws = self.db.get_workspace(workspace_id)?;
                let conv = self.db.get_conversation(conversation_id)?;
                let settings = self.db.load_app_settings()?;
                let (boundary, mode) = self.load_workspace_runtime(workspace_id)?;

                *state.reasoning.lock().unwrap_or_else(|p| p.into_inner()) = String::new();
                *state.text.lock().unwrap_or_else(|p| p.into_inner()) = String::new();

                let checkpoint = self.db.latest_compaction_checkpoint(conversation_id)?;
                let verbatim = self.db.list_messages(conversation_id, checkpoint.as_ref().map(|c| c.up_to_seq))?;
                let epoch_key = prefix_cache::PrefixEpochKey {
                    conversation_id: conversation_id.to_string(),
                    checkpoint_id: checkpoint.as_ref().map(|c| c.id.clone()),
                    model_id: model_id.to_string(),
                    permission_mode: mode,
                    session_mode: conv.session_mode,
                    plan_locked: conv.plan_mode.is_locked(),
                    core_files_fingerprint: crate::brain::bootstrap_budget::core_files_fingerprint(&self.paths),
                };
                let cached_snap = self.context_cache.lock().ok().and_then(|c| c.get_if_matching(&epoch_key));
                let (promoted_txt, story_txt) = match &cached_snap {
                    Some(snap) => (snap.promoted_txt.clone(), snap.story_txt.clone()),
                    None => self.brain.format_for_prompt(workspace_id, context_limit).await?,
                };

                let mut nudge = if let Some(stop_nudge) = pending_stop_nudge.take() {
                    Some(stop_nudge)
                } else if is_wrap_up {
                    Some(EphemeralNudge {
                        names: vec!["Step Limit Wrap-Up".into()], kind: "builtin".into(),
                        prompt: "Maximum tool steps reached. Summarize progress and next steps without invoking more tools.".into(),
                    })
                } else if step == 0 {
                    build_goal_plan_nudge(&conv, settings.max_goal_continuations)
                        .or(select_due_nudges(&self.db, &conv, step, supports_tools)?)
                        .or(select_task_progress_nudge(&self.db, &self.paths, &conv, supports_tools)?)
                } else {
                    select_due_nudges(&self.db, &conv, step, supports_tools)?
                        .or(select_task_progress_nudge(&self.db, &self.paths, &conv, supports_tools)?)
                };

                if step == 0 {
                    let user_hooks = load_all_runtime_hooks(&self.paths, boundary.workspace_root());
                    let empty_args = serde_json::json!({});
                    let mut hook_msgs = Vec::new();
                    for ev in if conv.turn_count <= 1 {
                        vec![HookEvent::SessionStart, HookEvent::PreInvocation]
                    } else {
                        vec![HookEvent::PreInvocation]
                    } {
                        let hctx = HookContext {
                            event: ev, workspace_id: &ws.id, workspace_root: boundary.workspace_root(),
                            conversation_id, tool_name: "", tool_summary: "", args: &empty_args,
                            resolved_path: None, command: None, output: None,
                            session_mode: conv.session_mode,
                            plan_locked: conv.plan_mode == crate::brain::types::PlanMode::Locked,
                            hooks_trusted: ws.hooks_trusted, boundary: &boundary, cancel: &state.cancel,
                        };
                        hook_msgs.extend(evaluate_lifecycle_event(&hctx, &user_hooks).await.ephemeral_messages);
                    }
                    if !hook_msgs.is_empty() {
                        let joined = hook_msgs.join("\n");
                        match nudge {
                            Some(ref mut n) => { n.names.push("Hook".into()); n.prompt.push('\n'); n.prompt.push_str(&joined); }
                            None => nudge = Some(EphemeralNudge { names: vec!["Hook".into()], kind: "hook".into(), prompt: joined }),
                        }
                    }
                }

                let completed_tasks = self.terminals.tasks().drain_completed_notifications(conversation_id);
                if !completed_tasks.is_empty() {
                    let lines: Vec<String> = completed_tasks
                        .iter()
                        .map(|t| {
                            format!(
                                "- Background task {} ({}) finished with status {:?}, exit_code={:?}.",
                                t.task_id, t.command_preview, t.status, t.exit_code
                            )
                        })
                        .collect();
                    let notice = format!("Completed background tasks:\n{}", lines.join("\n"));
                    match nudge {
                        Some(ref mut n) => { n.names.push("TaskDone".into()); n.prompt.push('\n'); n.prompt.push_str(&notice); }
                        None => nudge = Some(EphemeralNudge { names: vec!["TaskDone".into()], kind: "task_done".into(), prompt: notice }),
                    }
                }

                let mut extras = build_session_context_extras(
                    &self.db, &self.paths, &ws, &conv, &boundary, invoked_skill.take(),
                );
                if let Some(snap) = cached_snap {
                    extras.memory_index = snap.memory_index;
                    extras.recent_sessions = snap.recent_sessions;
                    extras.recent_workspace_artifacts = snap.recent_workspace_artifacts;
                } else if let Ok(mut cache) = self.context_cache.lock() {
                    cache.store_epoch(epoch_key, prefix_cache::FrozenPrefixSnapshot {
                        promoted_txt: promoted_txt.clone(),
                        story_txt: story_txt.clone(),
                        memory_index: extras.memory_index.clone(),
                        recent_sessions: extras.recent_sessions.clone(),
                        recent_workspace_artifacts: extras.recent_workspace_artifacts.clone(),
                    });
                }
                let orbit_now = crate::brain::session_story::render_compact_session_orbit(&extras.session_story_md);
                if let Ok(mut rt) = self.gephyros.lock() {
                    rt.set_memory_index(conversation_id, extras.memory_index.clone());
                }
                let artifacts_sig: String = extras.active_artifacts.iter().take(12)
                    .map(|a| format!("{}:{}", a.filename, a.updated_at))
                    .collect::<Vec<_>>().join("|");
                if let Ok(mut cache) = self.context_cache.lock() {
                    extras.suppress_story_orbit = !cache.check_and_mark_orbit(conversation_id, &orbit_now);
                    extras.suppress_active_artifacts = !cache.check_and_mark_artifacts(conversation_id, &artifacts_sig);
                    if let Some(sig) = extras.core_files.truncation_signature.take() {
                        if cache.mark_truncation_sig_new(conversation_id, &sig) {
                            let warn = format!(
                                "Global identity file(s) in ~/.crustagent/ exceeded their char cap and were 75/25 head-tail trimmed ({sig}). Tighten them to preserve full context."
                            );
                            match nudge {
                                Some(ref mut n) => { n.names.push("CoreBudget".into()); n.prompt.push('\n'); n.prompt.push_str(&warn); }
                                None => nudge = Some(EphemeralNudge { names: vec!["CoreBudget".into()], kind: "core_budget".into(), prompt: warn }),
                            }
                        }
                    }
                }
                if let Some(ref n) = nudge {
                    self.sink.emit(HarnessEvent::NudgeInjected {
                        conversation_id: conversation_id.to_string(), turn_id: state.turn_id.clone(),
                        seq: state.next_seq(), nudge_kind: n.kind.clone(), nudge_names: n.names.clone(),
                        summary: n.names.join(" + "),
                    });
                }
                let (mut req, est_tokens) = assemble_chat_request_with_extras(
                    model_id, supports_tools && !is_wrap_up, false, &ws, &boundary, mode,
                    &promoted_txt, &story_txt, checkpoint.as_ref(), &verbatim, nudge.as_ref(), Some(&extras),
                );
                let effort = self
                    .db
                    .get_conversation(conversation_id)
                    .map(|c| c.reasoning_effort)
                    .unwrap_or(conv.reasoning_effort);
                req.reasoning = build_reasoning_config(effort);
                tracing::debug!(
                    conversation_id = %conversation_id,
                    effort = %effort.as_str(),
                    reasoning = ?req.reasoning,
                    "configured outbound reasoning effort"
                );
                self.sink.emit(HarnessEvent::UsageUpdated {
                    conversation_id: conversation_id.to_string(), turn_id: state.turn_id.clone(),
                    seq: state.next_seq(), prompt_tokens: est_tokens, completion_tokens: 0,
                    total_tokens: est_tokens, context_limit, is_estimate: true,
                });

                let (reasoning_acc, text_acc, tool_calls, reasoning_details, step_usage) =
                    stream_llm_step(&self.db, &self.llm, &self.redactor, &*self.sink, conversation_id, context_limit, req, state).await?;

                if step_usage.is_some() { last_usage = step_usage.clone(); }
                let rd_json = (!reasoning_details.is_empty()).then(|| serde_json::to_string(&reasoning_details).ok()).flatten();
                let tc_wire: Vec<WireToolCall> = tool_calls.iter().map(|tc| WireToolCall {
                    id: tc.id.clone(), call_type: "function".into(),
                    function: WireToolFunction { name: tc.name.clone(), arguments: tc.arguments.clone() },
                }).collect();
                let tc_json = (!tc_wire.is_empty()).then(|| serde_json::to_string(&tc_wire).ok()).flatten();

                let asst_msg = self.db.append_message(
                    conversation_id, "assistant", &self.redactor.redact(&text_acc),
                    (!reasoning_acc.is_empty()).then_some(reasoning_acc.as_str()),
                    rd_json.as_deref(), tc_json.as_deref(), None,
                    step_usage.as_ref().map(|u| u.prompt_tokens as i64),
                    step_usage.as_ref().map(|u| u.completion_tokens as i64), "complete",
                )?;
                let _ = append_transcript_step(
                    &self.paths, &self.redactor, conversation_id, TranscriptStepType::AgentResponse,
                    &text_acc, (!reasoning_acc.is_empty()).then_some(reasoning_acc.as_str()), Vec::new(), "ok",
                );

                let used = step_usage.as_ref().map(|u| u.total_tokens).unwrap_or(est_tokens);
                let thresh = (settings.compaction_threshold_pct.clamp(50, 90) as f64) / 100.0;
                let should_compact = !compacted_this_batch && context_limit > 0 && (used as f64 / context_limit as f64) >= thresh;

                if tool_calls.is_empty() || is_wrap_up {
                    let decision = evaluate_stop_precedence(
                        &self.db, &self.paths, &*self.sink, &ws, &boundary, &conv,
                        &text_acc, &tool_calls, is_wrap_up, settings.max_goal_continuations,
                        &mut reconstruction_stop_strikes, &mut verification_strikes,
                        &mut walkthrough_strikes, &state.cancel,
                    ).await?;

                    if should_compact {
                        let _ = run_compaction(
                            &self.db, &self.brain, &self.llm, &self.redactor, &self.sink, &ws, &boundary,
                            mode, conversation_id, model_id, context_limit, supports_tools, "auto", state.cancel.clone(),
                        ).await;
                    }
                    match decision {
                        StopDecision::Continue(stop_nudge) => {
                            pending_stop_nudge = Some(stop_nudge);
                            if is_wrap_up { continue 'continuation; }
                            continue;
                        }
                        StopDecision::Finish(status) => return Ok((status.into(), Some(asst_msg.id), last_usage)),
                    }
                }

                let batch_deps = ToolBatchDeps {
                    db: &self.db, paths: &self.paths, brain: &self.brain, llm: &self.llm,
                    decisions: self.decisions.as_ref(), gephyros: &self.gephyros,
                    gate: &self.gate, terminals: &self.terminals, redactor: &self.redactor, sink: &self.sink,
                };
                match execute_tool_batch(
                    &batch_deps, &ws, &boundary, mode, conversation_id, &asst_msg.id,
                    &tool_calls, state, &mut invalid_arg_strikes,
                ).await {
                    Ok(compass_nudge) => {
                        if let Some(cn) = compass_nudge {
                            pending_stop_nudge = Some(cn);
                        }
                        let _ = gephyros_hook::maybe_queue_conscience_probe(
                            &self.gephyros, &self.db, &self.llm, &self.redactor, &settings,
                            conversation_id, &crate::gate::gephyros::TurnHealthObservation::default(),
                            state.cancel.clone(),
                        ).await;
                    }
                    Err(err) => {
                        if !matches!(err, CoreError::Cancelled)
                            && record_identical_error_strike(
                                &self.db, &*self.sink, conversation_id, &err.to_string(),
                                &mut last_error_sig, &mut error_strikes,
                            )?
                        {
                            return Ok(("paused".into(), Some(asst_msg.id), last_usage));
                        }
                        return Err(err);
                    }
                }
                last_error_sig = None;
                error_strikes = 0;

                if state.cancel.is_cancelled() { return Err(CoreError::Cancelled); }
                if should_compact && run_compaction(
                    &self.db, &self.brain, &self.llm, &self.redactor, &self.sink, &ws, &boundary,
                    mode, conversation_id, model_id, context_limit, supports_tools, "auto", state.cancel.clone(),
                ).await.is_ok() {
                    compacted_this_batch = true;
                }
            }
            return Ok(("max_steps".into(), None, last_usage));
        }
    }
}

struct ActiveTurnGuard {
    map: Arc<Mutex<HashMap<String, Arc<ActiveTurnState>>>>,
    conv_id: String,
}

impl Drop for ActiveTurnGuard {
    fn drop(&mut self) {
        if let Ok(mut map) = self.map.lock() { map.remove(&self.conv_id); }
    }
}

pub fn build_reasoning_config(
    effort: crate::brain::types::ReasoningEffort,
) -> Option<crate::openrouter::ReasoningConfig> {
    use crate::brain::types::ReasoningEffort;
    use crate::openrouter::ReasoningConfig;
    match effort {
        ReasoningEffort::Default => None,
        ReasoningEffort::Off => Some(ReasoningConfig { effort: None, enabled: Some(false) }),
        ReasoningEffort::Low => Some(ReasoningConfig { effort: Some("low".into()), enabled: None }),
        ReasoningEffort::Medium => Some(ReasoningConfig { effort: Some("medium".into()), enabled: None }),
        ReasoningEffort::High => Some(ReasoningConfig { effort: Some("high".into()), enabled: None }),
    }
}

#[cfg(test)]
mod tests {
    use super::build_reasoning_config;
    use crate::brain::types::ReasoningEffort;
    use crate::openrouter::ChatRequest;

    fn serialize_reasoning_field(effort: ReasoningEffort) -> serde_json::Value {
        let req = ChatRequest {
            model: "test/model".into(),
            messages: vec![],
            stream: true,
            tools: None,
            usage: None,
            reasoning: build_reasoning_config(effort),
        };
        serde_json::to_value(&req).unwrap()
    }

    #[test]
    fn reasoning_effort_defaults_to_low() {
        assert_eq!(ReasoningEffort::default(), ReasoningEffort::Low);
    }

    #[test]
    fn reasoning_config_wire_serialization() {
        let auto_json = serialize_reasoning_field(ReasoningEffort::Default);
        assert!(auto_json.get("reasoning").is_none(), "Default should omit reasoning field");

        let off_json = serialize_reasoning_field(ReasoningEffort::Off);
        assert_eq!(off_json.get("reasoning"), Some(&serde_json::json!({ "enabled": false })));

        let low_json = serialize_reasoning_field(ReasoningEffort::Low);
        assert_eq!(low_json.get("reasoning"), Some(&serde_json::json!({ "effort": "low" })));

        let med_json = serialize_reasoning_field(ReasoningEffort::Medium);
        assert_eq!(med_json.get("reasoning"), Some(&serde_json::json!({ "effort": "medium" })));

        let high_json = serialize_reasoning_field(ReasoningEffort::High);
        assert_eq!(high_json.get("reasoning"), Some(&serde_json::json!({ "effort": "high" })));
    }
}
