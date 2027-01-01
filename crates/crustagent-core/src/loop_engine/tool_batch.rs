use std::sync::{Arc, Mutex};
use std::time::Instant;

use chrono::Utc;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::brain::db::BrainDb;
use crate::brain::story::BrainService;
use crate::brain::types::{PermissionMode, PlanMode, ToolRunRecord, WorkspaceRecord};
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};
use crate::events::{EventSink, HarnessEvent};
use crate::gate::GateCoordinator;
use crate::hooks::user_loader::load_all_runtime_hooks;
use crate::loop_engine::compass_hook::{check_compass_before_tool, CompassCheckResult};
use crate::loop_engine::context::EphemeralNudge;
use crate::loop_engine::gephyros_hook::GephyrosRuntime;
use crate::loop_engine::ActiveTurnState;
use crate::openrouter::decisions::DecisionsClient;
use crate::openrouter::sse::CompletedToolCall;
use crate::openrouter::LlmClient;
use crate::security::boundary::WorkspaceBoundary;
use crate::security::redactor::Redactor;
use crate::tools::terminal::ActiveTerminalRegistry;
use crate::tools::{dispatch_tool, is_brain_tool, ToolContext, ToolSideEffect};

const MAX_INVALID_ARG_STRIKES: usize = 3;

pub struct ToolBatchDeps<'a> {
    pub db: &'a BrainDb,
    pub paths: &'a BrainPaths,
    pub brain: &'a BrainService,
    pub llm: &'a Arc<dyn LlmClient>,
    pub decisions: Option<&'a Arc<dyn DecisionsClient>>,
    pub gephyros: &'a Arc<Mutex<GephyrosRuntime>>,
    pub gate: &'a GateCoordinator,
    pub terminals: &'a ActiveTerminalRegistry,
    pub redactor: &'a Arc<Redactor>,
    pub sink: &'a Arc<dyn EventSink>,
}

/// Execute all tool calls emitted in a single assistant turn sequentially with strict
/// 1:1 `tool_call_id` closure (synthetic `skipped`/`cancelled` rows on Deny/Cancel).
#[allow(clippy::too_many_arguments)]
pub async fn execute_tool_batch(
    deps: &ToolBatchDeps<'_>,
    ws: &WorkspaceRecord,
    boundary: &WorkspaceBoundary,
    mode: PermissionMode,
    conversation_id: &str,
    assistant_msg_id: &str,
    tool_calls: &[CompletedToolCall],
    state: &Arc<ActiveTurnState>,
    invalid_arg_strikes: &mut usize,
) -> CoreResult<Option<EphemeralNudge>> {
    let user_hooks = load_all_runtime_hooks(deps.paths, boundary.workspace_root());
    let app_settings = deps.db.load_app_settings()?;
    let mut batch_halted_reason: Option<(&'static str, &'static str)> = None;
    let mut soft_compass_nudge: Option<EphemeralNudge> = None;

    for (pos, tc) in tool_calls.iter().enumerate() {
        if let Some((syn_status, syn_reason)) = batch_halted_reason {
            let body = json!({ "skipped": true, "reason": syn_reason }).to_string();
            deps.db.append_message(
                conversation_id,
                "tool",
                &body,
                None,
                None,
                None,
                Some(&tc.id),
                None,
                None,
                syn_status,
            )?;
            continue;
        }

        let tool_run_id = Uuid::new_v4().to_string();
        let args_val = match serde_json::from_str::<Value>(&tc.arguments) {
            Ok(v) if v.is_object() => {
                *invalid_arg_strikes = 0;
                v
            }
            _ => {
                *invalid_arg_strikes += 1;
                let err_body = json!({
                    "error": format!("Malformed JSON arguments for tool '{}'; retry with valid JSON object.", tc.name)
                })
                .to_string();
                deps.db.insert_tool_run(&ToolRunRecord {
                    id: tool_run_id,
                    conversation_id: conversation_id.to_string(),
                    message_id: assistant_msg_id.to_string(),
                    provider_call_id: tc.id.clone(),
                    call_index: pos as i64,
                    tool_name: tc.name.clone(),
                    tool_summary: format!("Invalid args: {}", tc.name),
                    args_json: deps.redactor.redact(&tc.arguments),
                    result_json: Some(err_body.clone()),
                    gate_decision: "invalid_args".into(),
                    status: "failed".into(),
                    duration_ms: Some(0),
                    created_at: Utc::now().to_rfc3339(),
                })?;
                deps.db.append_message(
                    conversation_id,
                    "tool",
                    &err_body,
                    None,
                    None,
                    None,
                    Some(&tc.id),
                    None,
                    None,
                    "complete",
                )?;
                if *invalid_arg_strikes >= MAX_INVALID_ARG_STRIKES {
                    batch_halted_reason = Some(("complete", "aborted after repeated invalid tool JSON"));
                }
                continue;
            }
        };

        let tool_summary = args_val
            .get("toolSummary")
            .and_then(Value::as_str)
            .unwrap_or(&tc.name)
            .to_string();
        let tool_action = args_val
            .get("toolAction")
            .and_then(Value::as_str)
            .unwrap_or(&tc.name)
            .to_string();
        let redacted_args = deps.redactor.redact(&tc.arguments);

        deps.db.insert_tool_run(&ToolRunRecord {
            id: tool_run_id.clone(),
            conversation_id: conversation_id.to_string(),
            message_id: assistant_msg_id.to_string(),
            provider_call_id: tc.id.clone(),
            call_index: pos as i64,
            tool_name: tc.name.clone(),
            tool_summary: tool_summary.clone(),
            args_json: redacted_args.clone(),
            result_json: None,
            gate_decision: "pending".into(),
            status: "running".into(),
            duration_ms: None,
            created_at: Utc::now().to_rfc3339(),
        })?;

        deps.sink.emit(HarnessEvent::ToolCallStarted {
            conversation_id: conversation_id.to_string(),
            turn_id: state.turn_id.clone(),
            seq: state.next_seq(),
            tool_run_id: tool_run_id.clone(),
            tool_name: tc.name.clone(),
            tool_summary: tool_summary.clone(),
            tool_action,
            args_preview_json: redacted_args,
        });

        // Reload rules per tool call so "Always Allow" on call #1 applies to call #2 in the same turn
        let saved_prefixes: Vec<String> = deps
            .db
            .list_permission_rules(&ws.id)?
            .into_iter()
            .filter(|r| r.rule_type == "command_prefix")
            .map(|r| r.pattern)
            .collect();
        let web_rules = deps.db.list_web_permission_rules(Some(&ws.id))?;

        let started = Instant::now();
        match check_compass_before_tool(
            deps.db,
            deps.paths,
            deps.decisions,
            deps.gephyros,
            &app_settings,
            mode,
            deps.gate,
            deps.redactor,
            deps.sink,
            &ws.id,
            conversation_id,
            &tool_run_id,
            &tc.name,
            &tool_summary,
            state,
        )
        .await?
        {
            CompassCheckResult::Proceed { soft_nudge } => {
                if soft_nudge.is_some() {
                    soft_compass_nudge = soft_nudge;
                }
            }
            CompassCheckResult::Denied { decision_label, reason } => {
                let dur_ms = started.elapsed().as_millis() as i64;
                let body = json!({
                    "permitted": false,
                    "denied": true,
                    "observation": format!("You proposed {}. The user declined it. Reason: {}.", tool_summary, deps.redactor.redact(&reason)),
                    "reason": deps.redactor.redact(&reason),
                })
                .to_string();
                deps.db.update_tool_run(&tool_run_id, decision_label, "denied", Some(&body), Some(dur_ms))?;
                deps.db.append_message(conversation_id, "tool", &body, None, None, None, Some(&tc.id), None, None, "complete")?;
                deps.sink.emit(HarnessEvent::ToolCallFinished {
                    conversation_id: conversation_id.to_string(),
                    turn_id: state.turn_id.clone(),
                    seq: state.next_seq(),
                    tool_run_id,
                    status: "denied".into(),
                    result_json: body,
                    duration_ms: dur_ms,
                });
                batch_halted_reason = Some(("complete", "skipped because earlier tool in batch was denied"));
                continue;
            }
        }
        let conv_now = deps.db.get_conversation(conversation_id)?;
        let tctx = ToolContext {
            workspace_id: &ws.id,
            workspace_name: &ws.name,
            conversation_id,
            turn_id: &state.turn_id,
            tool_run_id: &tool_run_id,
            boundary,
            permission_mode: mode,
            session_mode: conv_now.session_mode,
            plan_locked: conv_now.plan_mode == PlanMode::Locked,
            hooks_trusted: ws.hooks_trusted,
            user_hooks: &user_hooks,
            classifier_mode: app_settings.classifier_mode,
            classifier_auto_behavior: app_settings.classifier_auto_behavior,
            classifier_model_id: app_settings.classifier_model_id.as_deref(),
            classifier_policy_prompt: app_settings.classifier_policy_prompt.as_deref(),
            git_attribution: app_settings.git_attribution.clone(),
            active_model_id: conv_now.model_id.as_deref(),
            session_intent: conv_now.session_intent.as_deref(),
            llm: deps.llm,
            saved_prefixes: &saved_prefixes,
            web_rules: &web_rules,
            db: deps.db,
            paths: deps.paths,
            brain: deps.brain,
            gate: deps.gate,
            terminals: deps.terminals,
            redactor: deps.redactor,
            event_sink: deps.sink,
            next_seq: &|| state.next_seq(),
            cancel: state.cancel.clone(),
        };

        let sink_g = deps.sink.clone();
        let sink_r = deps.sink.clone();
        let sink_o = deps.sink.clone();
        let conv_r = conversation_id.to_string();
        let conv_o = conversation_id.to_string();
        let turn_r = state.turn_id.clone();
        let turn_o = state.turn_id.clone();
        let tr_o = tool_run_id.clone();
        let st_g = state.clone();
        let st_r = state.clone();
        let st_o = state.clone();

        let exec_res = dispatch_tool(
            &tctx,
            &tc.name,
            &tool_summary,
            &args_val,
            move |snap| {
                sink_g.emit(HarnessEvent::GateRequested {
                    conversation_id: snap.conversation_id.clone(),
                    turn_id: snap.turn_id.clone(),
                    seq: st_g.next_seq(),
                    gate_id: snap.gate_id.clone(),
                    tool_run_id: snap.tool_run_id.clone(),
                    tool_name: snap.spec.tool_name.clone(),
                    tool_summary: snap.spec.tool_summary.clone(),
                    reason: snap.spec.reason,
                    reason_detail: snap.spec.reason_detail.clone(),
                    target_display: snap.spec.target_display.clone(),
                    suggested_prefix: snap.spec.suggested_prefix.clone(),
                    allow_prefix_option: snap.spec.allow_prefix_option,
                    suggested_site: snap.spec.suggested_site.clone(),
                    allow_site_options: snap.spec.allow_site_options,
                });
            },
            move |gate_id, decision, saved_prefix| {
                sink_r.emit(HarnessEvent::GateResolved {
                    conversation_id: conv_r.clone(),
                    turn_id: turn_r.clone(),
                    seq: st_r.next_seq(),
                    gate_id: gate_id.to_string(),
                    decision: decision.clone(),
                    saved_prefix: saved_prefix.map(str::to_string),
                });
            },
            move |chunk| {
                sink_o.emit(HarnessEvent::ToolCallOutputDelta {
                    conversation_id: conv_o.clone(),
                    turn_id: turn_o.clone(),
                    seq: st_o.next_seq(),
                    tool_run_id: tr_o.clone(),
                    chunk: chunk.to_string(),
                });
            },
        )
        .await;

        let dur_ms = started.elapsed().as_millis() as i64;
        match exec_res {
            Ok(res) => {
                let out_str = res.output.to_string();
                deps.db.update_tool_run(
                    &tool_run_id,
                    &res.gate_decision_label,
                    &res.status,
                    Some(&out_str),
                    Some(dur_ms),
                )?;
                deps.db.append_message(
                    conversation_id,
                    "tool",
                    &out_str,
                    None,
                    None,
                    None,
                    Some(&tc.id),
                    None,
                    None,
                    "complete",
                )?;

                let is_story = matches!(
                    tc.name.as_str(),
                    "story_append" | "story_reflect" | "story_update_sections"
                );
                let is_reflect = tc.name == "story_reflect";
                let non_brain_delta = if is_brain_tool(&tc.name) { 0 } else { 1 };
                deps.db.increment_conversation_counters(
                    conversation_id,
                    0,
                    non_brain_delta,
                    is_story,
                    is_reflect,
                )?;

                let _ = crate::brain::transcript::append_transcript_step(
                    deps.paths,
                    deps.redactor,
                    conversation_id,
                    crate::brain::transcript::TranscriptStepType::ToolCall,
                    &tool_summary,
                    None,
                    vec![crate::brain::transcript::TranscriptToolCall {
                        id: tc.id.clone(),
                        name: tc.name.clone(),
                        args: args_val.clone(),
                        result: Some(out_str.clone()),
                    }],
                    &res.status,
                );

                if let Some(side) = res.side_effect {
                    match side {
                        ToolSideEffect::ArtifactUpdated(art) => {
                            deps.sink.emit(HarnessEvent::ArtifactUpdated {
                                conversation_id: conversation_id.to_string(),
                                artifact: art,
                            });
                        }
                        ToolSideEffect::BrainUpdated { workspace_id, scope } => {
                            deps.sink.emit(HarnessEvent::BrainUpdated {
                                workspace_id,
                                scope: scope.to_string(),
                            });
                        }
                        ToolSideEffect::SessionModeUpdated { mode } => {
                            let intent = deps
                                .db
                                .get_conversation(conversation_id)
                                .ok()
                                .and_then(|c| c.session_intent);
                            deps.sink.emit(HarnessEvent::SessionModeChanged {
                                conversation_id: conversation_id.to_string(),
                                session_mode: mode,
                                session_intent: intent,
                            });
                        }
                        ToolSideEffect::AgentFileEdited => {
                            deps.sink.emit(HarnessEvent::AgentEditsUpdated {
                                conversation_id: conversation_id.to_string(),
                            });
                        }
                    }
                }

                deps.sink.emit(HarnessEvent::ToolCallFinished {
                    conversation_id: conversation_id.to_string(),
                    turn_id: state.turn_id.clone(),
                    seq: state.next_seq(),
                    tool_run_id,
                    status: res.status,
                    result_json: out_str,
                    duration_ms: dur_ms,
                });

                if res.denied {
                    batch_halted_reason = Some(("complete", "skipped because earlier tool in batch was denied"));
                }
            }
            Err(CoreError::Cancelled) => {
                let body = json!({ "cancelled": true, "reason": "Turn cancelled by user" }).to_string();
                deps.db.update_tool_run(&tool_run_id, "cancelled", "cancelled", Some(&body), Some(dur_ms))?;
                deps.db.append_message(conversation_id, "tool", &body, None, None, None, Some(&tc.id), None, None, "cancelled")?;
                deps.sink.emit(HarnessEvent::ToolCallFinished {
                    conversation_id: conversation_id.to_string(),
                    turn_id: state.turn_id.clone(),
                    seq: state.next_seq(),
                    tool_run_id,
                    status: "cancelled".into(),
                    result_json: body,
                    duration_ms: dur_ms,
                });
                batch_halted_reason = Some(("cancelled", "cancelled by user"));
            }
            Err(e) => {
                let body = json!({ "error": deps.redactor.redact(&e.to_string()) }).to_string();
                deps.db.update_tool_run(&tool_run_id, "error", "failed", Some(&body), Some(dur_ms))?;
                deps.db.append_message(conversation_id, "tool", &body, None, None, None, Some(&tc.id), None, None, "complete")?;
                deps.sink.emit(HarnessEvent::ToolCallFinished {
                    conversation_id: conversation_id.to_string(),
                    turn_id: state.turn_id.clone(),
                    seq: state.next_seq(),
                    tool_run_id,
                    status: "failed".into(),
                    result_json: body,
                    duration_ms: dur_ms,
                });
            }
        }
    }
    Ok(soft_compass_nudge)
}
