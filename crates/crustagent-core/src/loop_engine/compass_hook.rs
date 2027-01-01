use std::sync::{Arc, Mutex};

use crate::brain::db::BrainDb;
use crate::brain::types::{AppSettings, PermissionMode};
use crate::brain::BrainPaths;
use crate::error::CoreResult;
use crate::events::{EventSink, HarnessEvent};
use crate::gate::compass::{
    build_compass_request, compass_outcome_to_signal, interpret_compass_response,
    is_mutating_stroke, CompassInput, CompassOutcome,
};
use crate::gate::gephyros::DeliveredPosture;
use crate::gate::gephyros_conscience::{conscience_probe_to_signal, inject_conscience_probe};
use crate::gate::policy::{GatePromptSpec, GateReason};
use crate::gate::{GateCoordinator, GateDecision};
use crate::loop_engine::context::EphemeralNudge;
use crate::loop_engine::gephyros_hook::GephyrosRuntime;
use crate::loop_engine::ActiveTurnState;
use crate::openrouter::decisions::DecisionsClient;
use crate::security::redactor::Redactor;

pub enum CompassCheckResult {
    Proceed { soft_nudge: Option<EphemeralNudge> },
    Denied { decision_label: &'static str, reason: String },
}

fn latest_user_spec(db: &BrainDb, conversation_id: &str) -> String {
    db.list_messages(conversation_id, None)
        .ok()
        .and_then(|msgs| msgs.into_iter().rev().find(|m| m.role == "user").map(|m| m.content))
        .unwrap_or_default()
}

fn session_intent_text(db: &BrainDb, conversation_id: &str) -> String {
    db.get_conversation(conversation_id).ok().and_then(|c| c.session_intent).unwrap_or_default()
}

fn recent_tool_runs_digest(db: &BrainDb, conversation_id: &str, redactor: &Redactor) -> String {
    let Ok(runs) = db.list_tool_runs(conversation_id) else {
        return String::new();
    };
    runs.iter()
        .rev()
        .take(3)
        .rev()
        .map(|r| {
            let summary = redactor.redact(&r.tool_summary);
            format!("{} [{}]: {}", r.tool_name, r.status, summary)
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn active_task_phase(paths: &BrainPaths, conversation_id: &str) -> String {
    let task_path = paths
        .conversation_artifacts_dir(conversation_id)
        .join("task_list.md");
    let Ok(content) = std::fs::read_to_string(task_path) else {
        return String::new();
    };
    content
        .lines()
        .find(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("- [/]") || trimmed.starts_with("- [ ]")
        })
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Evaluates the optional Decision Model Compass before executing a mutating tool call.
/// Strict black-and-white gate: does nothing unless `decision_model_enabled` is true
/// and both `decision_model_id` and `decisions` client are configured.
#[allow(clippy::too_many_arguments)]
pub async fn check_compass_before_tool(
    db: &BrainDb,
    paths: &BrainPaths,
    decisions: Option<&Arc<dyn DecisionsClient>>,
    gephyros: &Arc<Mutex<GephyrosRuntime>>,
    app_settings: &AppSettings,
    permission_mode: PermissionMode,
    gate: &GateCoordinator,
    redactor: &Redactor,
    sink: &Arc<dyn EventSink>,
    ws_id: &str,
    conversation_id: &str,
    tool_run_id: &str,
    tool_name: &str,
    tool_summary: &str,
    state: &Arc<ActiveTurnState>,
) -> CoreResult<CompassCheckResult> {
    if !app_settings.decision_model_enabled || !is_mutating_stroke(tool_name) {
        return Ok(CompassCheckResult::Proceed { soft_nudge: None });
    }
    let Some(model_id) = app_settings
        .decision_model_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return Ok(CompassCheckResult::Proceed { soft_nudge: None });
    };
    let Some(client) = decisions else {
        return Ok(CompassCheckResult::Proceed { soft_nudge: None });
    };

    let session_intent = session_intent_text(db, conversation_id);
    let user_spec = latest_user_spec(db, conversation_id);
    let active_phase = active_task_phase(paths, conversation_id);
    let recent_tool_runs = recent_tool_runs_digest(db, conversation_id, redactor);
    let context_snapshot = format!("phase: {active_phase} | tool: {tool_name}");
    let mut req = build_compass_request(
        &CompassInput {
            model_id,
            session_intent: &session_intent,
            user_spec: &user_spec,
            active_phase: &active_phase,
            recent_tool_runs: &recent_tool_runs,
            tool_name,
            proposed_summary: tool_summary,
        },
        redactor,
    );
    let queued_probe = gephyros.lock().ok().and_then(|rt| rt.take_conscience_probe(conversation_id));
    if let Some(ref probe) = queued_probe {
        inject_conscience_probe(&mut req, probe);
    }

    let raw_resp = client.evaluate_decisions(req, state.cancel.clone()).await.ok();
    let outcome = raw_resp
        .as_ref()
        .map(interpret_compass_response)
        .unwrap_or(CompassOutcome::NoSignal);
    let probe_posture = match (queued_probe.as_deref(), raw_resp.as_ref()) {
        (Some(q), Some(resp)) => {
            let ps = conscience_probe_to_signal(resp, q, &context_snapshot, tool_name);
            gephyros.lock().ok().map(|mut rt| rt.evaluate_conscience_signal(conversation_id, &ps))
        }
        _ => None,
    };

    let advisory_only_turbo = permission_mode == PermissionMode::Turbo && tool_name != "run_command";
    let signal = compass_outcome_to_signal(&outcome, &context_snapshot, tool_name);
    let posture = gephyros
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .evaluate_compass_signal(conversation_id, &outcome, &signal);
    let mut result = match posture {
        DeliveredPosture::NoSignalHonest { topic, .. } => {
            tracing::debug!(tool = %topic, "compass emitted NoSignal");
            Ok(CompassCheckResult::Proceed { soft_nudge: None })
        }
        DeliveredPosture::Suppressed => Ok(CompassCheckResult::Proceed { soft_nudge: None }),
        DeliveredPosture::SilentRelay { payload, .. } => {
            if matches!(outcome, CompassOutcome::SoftDelta { .. }) || advisory_only_turbo {
                Ok(CompassCheckResult::Proceed {
                    soft_nudge: Some(EphemeralNudge {
                        names: vec!["Compass Check".into()],
                        kind: "compass".into(),
                        prompt: payload,
                    }),
                })
            } else {
                // HardConflict/Dilemma escalate to the human gate below.
                prompt_compass_gate(
                    gate, sink, ws_id, conversation_id, tool_run_id, tool_name, tool_summary,
                    &payload, state,
                )
                .await
            }
        }
        DeliveredPosture::EscalateConflict { positions, .. } => {
            let reason = positions.last().cloned().unwrap_or_else(|| "Compass conflict requires review.".into());
            if advisory_only_turbo {
                return Ok(CompassCheckResult::Proceed {
                    soft_nudge: Some(EphemeralNudge {
                        names: vec!["Compass Check".into()],
                        kind: "compass".into(),
                        prompt: reason,
                    }),
                });
            }
            prompt_compass_gate(
                gate, sink, ws_id, conversation_id, tool_run_id, tool_name, tool_summary,
                &reason, state,
            )
            .await
        }
        DeliveredPosture::Hypothesis { reason, .. } => {
            tracing::debug!(tool = tool_name, reason = %reason, "compass signal downgraded to hypothesis");
            Ok(CompassCheckResult::Proceed { soft_nudge: None })
        }
        DeliveredPosture::FlagWithoutCausalStory { payload, .. } => {
            tracing::debug!(tool = tool_name, flag = %payload, "compass flag without causal snapshot");
            Ok(CompassCheckResult::Proceed { soft_nudge: None })
        }
        DeliveredPosture::HardVeto { reason, .. } | DeliveredPosture::Hold { payload: reason, .. } => {
            if advisory_only_turbo {
                return Ok(CompassCheckResult::Proceed {
                    soft_nudge: Some(EphemeralNudge {
                        names: vec!["Compass Check".into()],
                        kind: "compass".into(),
                        prompt: reason,
                    }),
                });
            }
            prompt_compass_gate(
                gate, sink, ws_id, conversation_id, tool_run_id, tool_name, tool_summary,
                &reason, state,
            )
            .await
        }
    };
    if let (Ok(CompassCheckResult::Proceed { ref mut soft_nudge }), Some(DeliveredPosture::SilentRelay { payload, .. })) = (result.as_mut(), probe_posture) {
        if let Some(ref mut n) = soft_nudge { n.prompt.push('\n'); n.prompt.push_str(&payload); }
        else { *soft_nudge = Some(EphemeralNudge { names: vec!["Compass Check".into()], kind: "compass".into(), prompt: payload }); }
    }
    result
}

#[allow(clippy::too_many_arguments)]
async fn prompt_compass_gate(
    gate: &GateCoordinator,
    sink: &Arc<dyn EventSink>,
    ws_id: &str,
    conversation_id: &str,
    tool_run_id: &str,
    tool_name: &str,
    tool_summary: &str,
    reason: &str,
    state: &Arc<ActiveTurnState>,
) -> CoreResult<CompassCheckResult> {
    let spec = GatePromptSpec {
        tool_name: tool_name.to_string(),
        tool_summary: tool_summary.to_string(),
        reason: GateReason::SecureCommand,
        reason_detail: format!("[Spec/Scope Check] {reason}"),
        target_display: tool_summary.to_string(),
        allow_prefix_option: false,
        suggested_prefix: None,
        allow_site_options: false,
        suggested_site: None,
    };
    let sink_g = sink.clone();
    let st_g = state.clone();
    let (gate_id, decision) = gate
        .request_approval(
            ws_id.to_string(),
            conversation_id.to_string(),
            state.turn_id.clone(),
            tool_run_id.to_string(),
            None,
            spec,
            state.cancel.clone(),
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
                    suggested_prefix: None,
                    allow_prefix_option: false,
                    suggested_site: None,
                    allow_site_options: false,
                });
            },
        )
        .await?;
    sink.emit(HarnessEvent::GateResolved {
        conversation_id: conversation_id.to_string(),
        turn_id: state.turn_id.clone(),
        seq: state.next_seq(),
        gate_id,
        decision: decision.clone(),
        saved_prefix: None,
    });
    match decision {
        GateDecision::Deny { reason: r } => Ok(CompassCheckResult::Denied {
            decision_label: "compass_denied",
            reason: r.unwrap_or_else(|| reason.to_string()),
        }),
        GateDecision::DenyWithGuidance { guidance } => Ok(CompassCheckResult::Denied {
            decision_label: "compass_deny_with_guidance",
            reason: guidance,
        }),
        _ => Ok(CompassCheckResult::Proceed { soft_nudge: None }),
    }
}
