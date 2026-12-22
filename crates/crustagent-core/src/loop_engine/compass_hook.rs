use std::sync::Arc;

use crate::brain::db::BrainDb;
use crate::brain::types::AppSettings;
use crate::brain::BrainPaths;
use crate::error::CoreResult;
use crate::events::{EventSink, HarnessEvent};
use crate::gate::compass::{
    build_compass_request, interpret_compass_response, is_mutating_stroke, CompassInput,
    CompassOutcome,
};
use crate::gate::policy::{GatePromptSpec, GateReason};
use crate::gate::{GateCoordinator, GateDecision};
use crate::loop_engine::context::EphemeralNudge;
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
        .and_then(|msgs| {
            msgs.into_iter()
                .rev()
                .find(|m| m.role == "user")
                .map(|m| m.content)
        })
        .unwrap_or_default()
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
    app_settings: &AppSettings,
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

    let user_spec = latest_user_spec(db, conversation_id);
    let active_phase = active_task_phase(paths, conversation_id);
    let req = build_compass_request(
        &CompassInput {
            model_id,
            user_spec: &user_spec,
            active_phase: &active_phase,
            tool_name,
            proposed_summary: tool_summary,
        },
        redactor,
    );

    let resp = match client.evaluate_decisions(req, state.cancel.clone()).await {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(tool = tool_name, error = %redactor.redact(&e.to_string()), "compass check failed soft");
            return Ok(CompassCheckResult::Proceed { soft_nudge: None });
        }
    };

    match interpret_compass_response(&resp) {
        CompassOutcome::Aligned => Ok(CompassCheckResult::Proceed { soft_nudge: None }),
        CompassOutcome::SoftDelta { message } => Ok(CompassCheckResult::Proceed {
            soft_nudge: Some(EphemeralNudge {
                names: vec!["Compass Check".into()],
                kind: "compass".into(),
                prompt: message,
            }),
        }),
        CompassOutcome::HardConflict { reason } | CompassOutcome::Dilemma { reason } => {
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
                    reason: r.unwrap_or_else(|| reason),
                }),
                GateDecision::DenyWithGuidance { guidance } => Ok(CompassCheckResult::Denied {
                    decision_label: "compass_deny_with_guidance",
                    reason: guidance,
                }),
                _ => Ok(CompassCheckResult::Proceed { soft_nudge: None }),
            }
        }
    }
}
