use std::sync::Arc;

use chrono::{DateTime, Utc};
use serde_json::Value;
use tokio::sync::mpsc;

use crate::brain::db::BrainDb;
use crate::brain::distiller::{parse_distill_args, DistillArgs};
use crate::brain::types::{ConversationRecord, GoalStatus, PlanMode, WorkspaceRecord};
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};
use crate::events::{EventSink, HarnessEvent};
use crate::hooks::evaluate_lifecycle_event;
use crate::hooks::types::{HookContext, HookDecision, HookEvent};
use crate::hooks::user_loader::load_all_runtime_hooks;
use crate::loop_engine::context::EphemeralNudge;
use crate::loop_engine::session_lock::evaluate_reconstruction_stop_hook;
use crate::loop_engine::ActiveTurnState;
use crate::openrouter::sse::{CompletedToolCall, StreamEvent, TokenUsage};
use crate::openrouter::{ChatRequest, LlmClient};
use crate::security::boundary::WorkspaceBoundary;
use crate::security::redactor::Redactor;

pub const GOAL_COMPLETE_SENTINEL: &str = "<!-- GOAL_COMPLETE -->";
pub const GOAL_CANCELLED_SENTINEL: &str = "<!-- GOAL_CANCELLED -->";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnCommand {
    Normal,
    CancelGoal,
    Compact { focus_note: Option<String> },
    Dream,
    Distill(DistillArgs),
}

#[derive(Debug, Clone)]
pub enum StopDecision {
    Continue(EphemeralNudge),
    Finish(&'static str),
}

pub fn emit_goal_state(sink: &dyn EventSink, conv: &ConversationRecord) {
    sink.emit(HarnessEvent::GoalStateChanged {
        conversation_id: conv.id.clone(),
        goal_status: conv.goal_status,
        goal_prompt: conv.goal_prompt.clone(),
        goal_continuations: conv.goal_continuations,
        goal_started_at: conv.goal_started_at.clone(),
    });
}

pub fn emit_plan_mode(sink: &dyn EventSink, conv_id: &str, plan_mode: PlanMode) {
    sink.emit(HarnessEvent::PlanModeChanged {
        conversation_id: conv_id.to_string(),
        plan_mode,
    });
}

pub fn cancel_goal_state(
    db: &BrainDb,
    sink: &dyn EventSink,
    conv_id: &str,
) -> CoreResult<ConversationRecord> {
    let conv = db.get_conversation(conv_id)?;
    let updated = db.set_goal_state(
        conv_id,
        GoalStatus::Cancelled,
        conv.goal_prompt.as_deref(),
        conv.goal_continuations,
        conv.goal_started_at.as_deref(),
    )?;
    emit_goal_state(sink, &updated);
    Ok(updated)
}

pub fn resume_goal_state(
    db: &BrainDb,
    sink: &dyn EventSink,
    conv_id: &str,
    extra_continuations: Option<u32>,
) -> CoreResult<ConversationRecord> {
    let conv = db.get_conversation(conv_id)?;
    let next_cont = match extra_continuations {
        Some(extra) if extra > 0 => conv.goal_continuations.saturating_sub(extra as i64),
        _ => conv.goal_continuations,
    };
    let started_at = conv
        .goal_started_at
        .clone()
        .unwrap_or_else(|| Utc::now().to_rfc3339());
    let updated = db.set_goal_state(
        conv_id,
        GoalStatus::Active,
        conv.goal_prompt.as_deref(),
        next_cont,
        Some(&started_at),
    )?;
    emit_goal_state(sink, &updated);
    Ok(updated)
}

pub fn exit_plan_mode_state(
    db: &BrainDb,
    sink: &dyn EventSink,
    conv_id: &str,
) -> CoreResult<ConversationRecord> {
    let updated = db.set_plan_mode(conv_id, PlanMode::Inactive)?;
    emit_plan_mode(sink, conv_id, PlanMode::Inactive);
    Ok(updated)
}

/// Parses `/goal`, `/cancel-goal`, `/plan`, and `/compact` at the turn boundary
/// and mutates SQLite + emits events before the ReAct loop begins.
pub fn prepare_goal_and_plan_turn(
    db: &BrainDb,
    sink: &dyn EventSink,
    mut conv: ConversationRecord,
    trimmed_input: &str,
) -> CoreResult<(ConversationRecord, TurnCommand)> {
    let conv_id = conv.id.clone();
    if let Some(rest) = trimmed_input.strip_prefix('/') {
        let mut parts = rest.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("").trim();
        let arg_rest = parts.next().map(str::trim).filter(|s| !s.is_empty());

        if cmd.eq_ignore_ascii_case("cancel-goal") {
            let updated = cancel_goal_state(db, sink, &conv_id)?;
            return Ok((updated, TurnCommand::CancelGoal));
        }
        if cmd.eq_ignore_ascii_case("dream") {
            return Ok((conv, TurnCommand::Dream));
        }
        if cmd.eq_ignore_ascii_case("compact") {
            return Ok((
                conv,
                TurnCommand::Compact {
                    focus_note: arg_rest.map(str::to_string),
                },
            ));
        }
        if cmd.eq_ignore_ascii_case("goal") {
            let prompt = arg_rest.unwrap_or("Complete the active objective");
            let now = Utc::now().to_rfc3339();
            conv = db.set_goal_state(&conv_id, GoalStatus::Active, Some(prompt), 0, Some(&now))?;
            emit_goal_state(sink, &conv);
            return Ok((conv, TurnCommand::Normal));
        }
        if cmd.eq_ignore_ascii_case("plan") {
            conv = db.set_plan_mode(&conv_id, PlanMode::Locked)?;
            emit_plan_mode(sink, &conv_id, PlanMode::Locked);
            return Ok((conv, TurnCommand::Normal));
        }
        if cmd.eq_ignore_ascii_case("distill") {
            conv = db.set_plan_mode(&conv_id, PlanMode::Locked)?;
            emit_plan_mode(sink, &conv_id, PlanMode::Locked);
            return Ok((conv, TurnCommand::Distill(parse_distill_args(arg_rest))));
        }
    }

    if conv.plan_mode == PlanMode::AwaitingProceed {
        conv = exit_plan_mode_state(db, sink, &conv_id)?;
    }

    Ok((conv, TurnCommand::Normal))
}

pub fn format_elapsed(started_at: Option<&str>) -> String {
    let Some(raw) = started_at else {
        return "0m00s".to_string();
    };
    let Ok(parsed) = DateTime::parse_from_rfc3339(raw) else {
        return "0m00s".to_string();
    };
    let secs = (Utc::now() - parsed.with_timezone(&Utc)).num_seconds().max(0);
    format!("{}m{:02}s", secs / 60, secs % 60)
}

pub fn build_goal_plan_nudge(
    conv: &ConversationRecord,
    max_continuations: u32,
) -> Option<EphemeralNudge> {
    if conv.plan_mode == PlanMode::Locked {
        return Some(EphemeralNudge {
            names: vec!["Plan Mode Lock".into()],
            kind: "plan_mode".into(),
            prompt: "PLAN MODE (/plan): You are in read-only planning mode. Explore using read-only tools, write a structured plan via `write_artifact(filename='PLAN.md', artifact_kind='plan', push_to_user=true)`, and present it for user review. Workspace mutations and shell commands are disabled.".into(),
        });
    }
    if conv.goal_status == GoalStatus::Active {
        let goal_text = conv.goal_prompt.as_deref().unwrap_or("Active goal");
        let elapsed = format_elapsed(conv.goal_started_at.as_deref());
        return Some(EphemeralNudge {
            names: vec!["Active Goal Contract".into()],
            kind: "goal_contract".into(),
            prompt: format!(
                "<ADDITIONAL_METADATA>\n/goal active (continuation {}/{}, elapsed {}): {}\nVerify every deliverable against real files, tests, or build output on the same causal arc. Never reframe partial passes or unverified claims as complete. Only emit `{}` when 100% verified, or `{}` if the user asked to stop.\n</ADDITIONAL_METADATA>",
                conv.goal_continuations,
                max_continuations,
                elapsed,
                goal_text,
                GOAL_COMPLETE_SENTINEL,
                GOAL_CANCELLED_SENTINEL
            ),
        });
    }
    None
}

/// Evaluates Stop-hook precedence when `tool_calls.is_empty()` or `is_wrap_up`:
/// 1. ReconstructionLocked -> 2. PlanLocked -> 3. User Stop Hooks -> 4a. Evidence Self-Check -> 4b. Conditional Walkthrough -> 5. /goal Stop-Hook.
#[allow(clippy::too_many_arguments)]
pub async fn evaluate_stop_precedence(
    db: &BrainDb,
    paths: &BrainPaths,
    sink: &dyn EventSink,
    ws: &WorkspaceRecord,
    boundary: &WorkspaceBoundary,
    conv: &ConversationRecord,
    text_acc: &str,
    tool_calls: &[CompletedToolCall],
    is_wrap_up: bool,
    max_continuations: u32,
    reconstruction_strikes: &mut usize,
    verification_strikes: &mut usize,
    walkthrough_strikes: &mut usize,
    cancel: &tokio_util::sync::CancellationToken,
) -> CoreResult<StopDecision> {
    if !is_wrap_up {
        if let Some(nudge) = evaluate_reconstruction_stop_hook(
            db,
            sink,
            &conv.id,
            text_acc,
            reconstruction_strikes,
        )? {
            return Ok(StopDecision::Continue(nudge));
        }
    }

    if conv.plan_mode == PlanMode::Locked && tool_calls.is_empty() {
        let _ = db.set_plan_mode(&conv.id, PlanMode::AwaitingProceed)?;
        emit_plan_mode(sink, &conv.id, PlanMode::AwaitingProceed);
        return Ok(StopDecision::Finish("completed"));
    }

    if !is_wrap_up {
        let user_hooks = load_all_runtime_hooks(paths, boundary.workspace_root());
        if !user_hooks.is_empty() {
            let empty_args = serde_json::json!({});
            let ctx = HookContext {
                event: HookEvent::Stop,
                workspace_id: &ws.id,
                workspace_root: boundary.workspace_root(),
                conversation_id: &conv.id,
                tool_name: "",
                tool_summary: "",
                args: &empty_args,
                resolved_path: None,
                command: None,
                output: None,
                session_mode: conv.session_mode,
                plan_locked: conv.plan_mode.is_locked(),
                hooks_trusted: ws.hooks_trusted,
                boundary,
                cancel,
            };
            let outcome = evaluate_lifecycle_event(&ctx, &user_hooks).await;
            if outcome.decision != HookDecision::Allow || !outcome.ephemeral_messages.is_empty() {
                let msg = if !outcome.ephemeral_messages.is_empty() {
                    outcome.ephemeral_messages.join("\n")
                } else {
                    outcome
                        .reason
                        .unwrap_or_else(|| "User Stop hook requested continuation.".into())
                };
                return Ok(StopDecision::Continue(EphemeralNudge {
                    names: vec!["User Stop Hook".into()],
                    kind: "user_stop_hook".into(),
                    prompt: msg,
                }));
            }
        }
    }

    if !is_wrap_up && tool_calls.is_empty() && !text_acc.contains(GOAL_CANCELLED_SENTINEL) {
        if let Ok(ev) = crate::loop_engine::task_evidence::inspect_task_evidence(db, paths, &conv.id) {
            if *verification_strikes < 1 && ev.needs_post_edit_verification() {
                *verification_strikes += 1;
                let detail = ev
                    .last_terminal_summary
                    .as_deref()
                    .map(|s| format!(" Latest terminal result: `{s}`."))
                    .unwrap_or_default();
                let finalize = if ev.has_task_list {
                    " before marking tasks `[x]` and writing `walkthrough.md`"
                } else {
                    ""
                };
                let prompt = if ev.workspace_has_test_suite {
                    format!(
                        "STOP INTERCEPTED (Verification Self-Check): You modified executable workspace files, but there is no passing post-edit test, lint, or build run in your terminal history yet (or your last command failed).{detail} Run the relevant tests, build, or live check to verify your changes actually work (with no silent fallbacks or swallowed errors){finalize}, or report any unverified surface honestly if no runner exists."
                    )
                } else {
                    format!(
                        "STOP INTERCEPTED (Verification Self-Check): You modified executable files in a workspace with no test suite yet.{detail} Verify your changes by running or building the code directly, and offer to build a basic test suite for the user{finalize}."
                    )
                };
                return Ok(StopDecision::Continue(EphemeralNudge {
                    names: vec!["Verification Self-Check".into()],
                    kind: "task_verification_gate".into(),
                    prompt,
                }));
            }
            if ev.has_task_list
                && *walkthrough_strikes < 1
                && (!ev.has_walkthrough || (ev.has_code_edits && !ev.walkthrough_after_last_edit))
            {
                *walkthrough_strikes += 1;
                return Ok(StopDecision::Continue(EphemeralNudge {
                    names: vec!["Paired Walkthrough Gate".into()],
                    kind: "task_walkthrough_gate".into(),
                    prompt: "STOP INTERCEPTED (Paired Walkthrough): You created `task_list.md` for this task, but have not written a post-edit `walkthrough.md` yet. Finalize completed items (`[x]`) in `task_list.md` and write `walkthrough.md` (`artifact_kind='walkthrough'`, `push_to_user=true`) summarizing what changed and citing exact verification commands and outputs.".into(),
                }));
            }
        }
    }

    if conv.goal_status == GoalStatus::Active {
        if tool_calls.is_empty() && text_acc.contains(GOAL_COMPLETE_SENTINEL) {
            let updated = db.set_goal_state(
                &conv.id,
                GoalStatus::Completed,
                conv.goal_prompt.as_deref(),
                conv.goal_continuations,
                conv.goal_started_at.as_deref(),
            )?;
            emit_goal_state(sink, &updated);
            return Ok(StopDecision::Finish("completed"));
        }
        if tool_calls.is_empty() && text_acc.contains(GOAL_CANCELLED_SENTINEL) {
            let updated = db.set_goal_state(
                &conv.id,
                GoalStatus::Cancelled,
                conv.goal_prompt.as_deref(),
                conv.goal_continuations,
                conv.goal_started_at.as_deref(),
            )?;
            emit_goal_state(sink, &updated);
            return Ok(StopDecision::Finish("cancelled"));
        }

        if conv.goal_continuations >= max_continuations as i64 {
            let updated = db.set_goal_state(
                &conv.id,
                GoalStatus::Paused,
                conv.goal_prompt.as_deref(),
                conv.goal_continuations,
                conv.goal_started_at.as_deref(),
            )?;
            emit_goal_state(sink, &updated);
            return Ok(StopDecision::Finish("paused"));
        }

        let updated = db.increment_goal_continuations(&conv.id)?;
        emit_goal_state(sink, &updated);
        let elapsed = format_elapsed(updated.goal_started_at.as_deref());
        let goal_text = updated.goal_prompt.as_deref().unwrap_or("Active goal");
        return Ok(StopDecision::Continue(EphemeralNudge {
            names: vec![format!("Goal Stop-Hook ({}/{})", updated.goal_continuations, max_continuations)],
            kind: "goal_stop_hook".into(),
            prompt: format!(
                "Goal Stop-Hook (continuation #{}/{}, elapsed {}): Do not stop early. Re-read the original goal (`{}`), verify every deliverable against real output, and continue — or emit `{}` when 100% verified.",
                updated.goal_continuations, max_continuations, elapsed, goal_text, GOAL_COMPLETE_SENTINEL
            ),
        }));
    }

    Ok(StopDecision::Finish(if is_wrap_up {
        "max_steps"
    } else {
        "completed"
    }))
}

/// T17: Pauses an active `/goal` after 3 consecutive identical errors.
pub fn record_identical_error_strike(
    db: &BrainDb,
    sink: &dyn EventSink,
    conv_id: &str,
    err_sig: &str,
    last_err: &mut Option<String>,
    strikes: &mut usize,
) -> CoreResult<bool> {
    if last_err.as_deref() == Some(err_sig) {
        *strikes += 1;
    } else {
        *last_err = Some(err_sig.to_string());
        *strikes = 1;
    }
    if *strikes >= 3 {
        let conv = db.get_conversation(conv_id)?;
        if conv.goal_status == GoalStatus::Active {
            let updated = db.set_goal_state(
                conv_id,
                GoalStatus::Paused,
                conv.goal_prompt.as_deref(),
                conv.goal_continuations,
                conv.goal_started_at.as_deref(),
            )?;
            emit_goal_state(sink, &updated);
            return Ok(true);
        }
    }
    Ok(false)
}

#[allow(clippy::too_many_arguments)]
pub async fn stream_llm_step(
    db: &BrainDb,
    llm: &Arc<dyn LlmClient>,
    redactor: &Redactor,
    sink: &dyn EventSink,
    conversation_id: &str,
    context_limit: u64,
    req: ChatRequest,
    state: &Arc<ActiveTurnState>,
) -> CoreResult<(String, String, Vec<CompletedToolCall>, Vec<Value>, Option<TokenUsage>)> {
    let (tx, mut rx) = mpsc::channel(128);
    let llm_c = llm.clone();
    let cancel_c = state.cancel.clone();
    let stream_handle = tokio::spawn(async move { llm_c.stream_chat(req, cancel_c, tx).await });

    let (mut reasoning_acc, mut text_acc) = (String::new(), String::new());
    let (mut tool_calls, mut reasoning_details, mut step_usage) = (Vec::new(), Vec::new(), None);

    while let Some(ev) = rx.recv().await {
        match ev {
            StreamEvent::Keepalive | StreamEvent::ToolCallProgress { .. } => {}
            StreamEvent::ReasoningDelta(d) => {
                reasoning_acc.push_str(&d);
                state.reasoning.lock().unwrap_or_else(|p| p.into_inner()).push_str(&d);
                sink.emit(HarnessEvent::ReasoningDelta {
                    conversation_id: conversation_id.to_string(), turn_id: state.turn_id.clone(),
                    seq: state.next_seq(), delta: d,
                });
            }
            StreamEvent::TextDelta(d) => {
                text_acc.push_str(&d);
                state.text.lock().unwrap_or_else(|p| p.into_inner()).push_str(&d);
                sink.emit(HarnessEvent::TextDelta {
                    conversation_id: conversation_id.to_string(), turn_id: state.turn_id.clone(),
                    seq: state.next_seq(), delta: d,
                });
            }
            StreamEvent::Usage(u) => {
                step_usage = Some(u.clone());
                sink.emit(HarnessEvent::UsageUpdated {
                    conversation_id: conversation_id.to_string(), turn_id: state.turn_id.clone(),
                    seq: state.next_seq(), prompt_tokens: u.prompt_tokens,
                    completion_tokens: u.completion_tokens, total_tokens: u.total_tokens,
                    context_limit, is_estimate: false,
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
            let _ = db.append_message(
                conversation_id, "assistant", &redactor.redact(&text_acc),
                (!reasoning_acc.is_empty()).then_some(reasoning_acc.as_str()), None, None, None, None, None, st,
            );
        }
        return Err(err);
    }
    Ok((reasoning_acc, text_acc, tool_calls, reasoning_details, step_usage))
}
