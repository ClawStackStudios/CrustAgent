use serde_json::{json, Value};

use crate::error::CoreResult;
use crate::gate::policy::GateVerdict;
use crate::gate::{GateDecision, PendingGateSnapshot};
use crate::security::redactor::Redactor;
use crate::tools::{ToolContext, ToolExecResult};

/// Format a first-person environmental denial observation (no meta-harness leakage).
pub fn format_denied_observation(action: &str, reason: &str, redactor: &Redactor) -> Value {
    let clean_action = redactor.redact(action.trim());
    let clean_reason = redactor.redact(reason.trim());
    json!({
        "permitted": false,
        "denied": true,
        "observation": format!("You attempted {clean_action}. The environment did not permit it. Reason: {clean_reason}."),
        "reason": clean_reason,
    })
}

/// Format a first-person user-declined observation.
pub fn format_user_declined_observation(action: &str, reason: Option<&str>, redactor: &Redactor) -> Value {
    let clean_action = redactor.redact(action.trim());
    let clean_reason = redactor.redact(reason.map(str::trim).filter(|s| !s.is_empty()).unwrap_or("No reason provided"));
    json!({
        "permitted": false,
        "denied": true,
        "observation": format!("You proposed {clean_action}. The user declined it. Reason: {clean_reason}."),
        "reason": clean_reason,
    })
}

/// Format a first-person pending-confirmation status message.
pub fn format_pending_observation(action: &str) -> String {
    format!("You proposed {}. The user has not yet confirmed. Awaiting.", action.trim())
}

/// Option-4 helper: build a steered-denial `ToolExecResult` for `GateDecision::DenyWithGuidance`.
pub fn format_deny_with_guidance_result(action: &str, guidance: &str, redactor: &Redactor) -> ToolExecResult {
    let clean_action = redactor.redact(action.trim());
    let clean_guidance = redactor.redact(guidance.trim());
    ToolExecResult {
        output: json!({
            "permitted": false,
            "denied": true,
            "guidance": clean_guidance,
            "observation": format!("You proposed {clean_action}. The user declined it and steered you: {clean_guidance}."),
            "reason": clean_guidance,
        }),
        gate_decision_label: "deny_with_guidance".into(),
        status: "denied".into(),
        denied: true,
        side_effect: None,
    }
}

/// Option-4 helper: canonical gate decision label for `GateDecision::SaveCondition`.
pub fn format_save_condition_label(persistent: bool) -> &'static str {
    if persistent { "saved_condition_permanent" } else { "saved_condition_session" }
}

fn denied_result(label: &str, output: Value) -> (String, Option<ToolExecResult>) {
    (
        label.into(),
        Some(ToolExecResult {
            output,
            gate_decision_label: label.into(),
            status: "denied".into(),
            denied: true,
            side_effect: None,
        }),
    )
}

pub async fn resolve_verdict<FG, FGR>(
    ctx: &ToolContext<'_>,
    verdict: GateVerdict,
    raw_command: Option<String>,
    on_gate_request: FG,
    on_gate_resolved: FGR,
) -> CoreResult<(String, Option<ToolExecResult>)>
where
    FG: FnOnce(&PendingGateSnapshot),
    FGR: FnOnce(&str, &GateDecision, Option<&str>),
{
    match verdict {
        GateVerdict::AutoAllow => Ok(("auto_allow".into(), None)),
        GateVerdict::HardDeny { reason } => {
            let action = raw_command.as_deref().unwrap_or("this action");
            Ok(denied_result("hard_blocked", format_denied_observation(action, &reason, ctx.redactor)))
        }
        GateVerdict::Prompt(mut spec) => {
            if ctx.classifier_mode == crate::brain::types::ClassifierMode::Auto {
                if ctx.classifier_auto_behavior == crate::gate::classifier::ClassifierAutoBehavior::ActiveGuard
                    && ctx.permission_mode == crate::brain::types::PermissionMode::Secure
                    && spec.reason == crate::gate::policy::GateReason::SecureCommand
                {
                    let assess = crate::gate::classifier::evaluate_with_active_guard(
                        ctx.classifier_mode,
                        ctx.classifier_auto_behavior,
                        ctx.classifier_model_id,
                        Some(ctx.llm.as_ref()),
                        ctx.classifier_policy_prompt,
                        &spec.tool_name,
                        &spec.target_display,
                        ctx.cancel.clone(),
                    )
                    .await;
                    if assess.allow {
                        return Ok(("auto_allow_classifier".into(), None));
                    }
                    if !assess.summary.is_empty() {
                        spec.reason_detail = format!("[Risk: {:?}] {} — {}", assess.risk, assess.summary, spec.reason_detail);
                    }
                    if spec.suggested_prefix.is_none() && spec.allow_prefix_option {
                        spec.suggested_prefix = assess.suggested_rule;
                    }
                } else {
                    let (risk, summary, suggested) = crate::gate::classifier::analyze_ambiguous(
                        ctx.classifier_mode,
                        ctx.classifier_model_id,
                        Some(ctx.llm.as_ref()),
                        &spec.tool_name,
                        &spec.target_display,
                        ctx.cancel.clone(),
                    )
                    .await;
                    if !summary.is_empty() {
                        spec.reason_detail = format!("[Risk: {risk:?}] {summary} — {}", spec.reason_detail);
                    }
                    if spec.suggested_prefix.is_none() && spec.allow_prefix_option {
                        spec.suggested_prefix = suggested;
                    }
                }
            }
            prompt_user_gate(ctx, spec, raw_command, on_gate_request, on_gate_resolved).await
        }
    }
}

async fn prompt_user_gate<FG, FGR>(
    ctx: &ToolContext<'_>,
    spec: crate::gate::policy::GatePromptSpec,
    raw_command: Option<String>,
    on_gate_request: FG,
    on_gate_resolved: FGR,
) -> CoreResult<(String, Option<ToolExecResult>)>
where
    FG: FnOnce(&PendingGateSnapshot),
    FGR: FnOnce(&str, &GateDecision, Option<&str>),
{
    let action_desc = raw_command
        .clone()
        .unwrap_or_else(|| format!("{} ({})", spec.tool_name, spec.target_display));
            let (gate_id, decision) = ctx
                .gate
                .request_approval(
                    ctx.workspace_id.to_string(),
                    ctx.conversation_id.to_string(),
                    ctx.turn_id.to_string(),
                    ctx.tool_run_id.to_string(),
                    raw_command,
                    spec,
                    ctx.cancel.clone(),
                    on_gate_request,
                )
                .await?;

            match &decision {
                GateDecision::AllowOnce => {
                    on_gate_resolved(&gate_id, &decision, None);
                    Ok(("allow_once".into(), None))
                }
                GateDecision::AlwaysAllowPrefix { prefix } => {
                    on_gate_resolved(&gate_id, &decision, Some(prefix));
                    Ok(("always_allow_prefix".into(), None))
                }
                GateDecision::AlwaysAllowSite { pattern } => {
                    on_gate_resolved(&gate_id, &decision, Some(pattern));
                    Ok(("always_allow_site".into(), None))
                }
                GateDecision::AlwaysDenySite { pattern } => {
                    on_gate_resolved(&gate_id, &decision, Some(pattern));
                    let msg = format!("Permanently denied site '{pattern}'");
                    Ok(denied_result("always_deny_site", format_user_declined_observation(&action_desc, Some(&msg), ctx.redactor)))
                }
                GateDecision::SaveCondition { action, condition_kind, pattern, session_only, .. } => {
                    let label = format_save_condition_label(!*session_only);
                    on_gate_resolved(&gate_id, &decision, Some(pattern));
                    if action == "deny" {
                        let msg = format!("Saved rule '{condition_kind}:{pattern}'");
                        Ok(denied_result(label, format_user_declined_observation(&action_desc, Some(&msg), ctx.redactor)))
                    } else {
                        Ok((label.into(), None))
                    }
                }
                GateDecision::DenyWithGuidance { guidance } => {
                    on_gate_resolved(&gate_id, &decision, None);
                    Ok(("deny_with_guidance".into(), Some(format_deny_with_guidance_result(&action_desc, guidance, ctx.redactor))))
                }
                GateDecision::Deny { reason } => {
                    on_gate_resolved(&gate_id, &decision, None);
                    Ok(denied_result("denied", format_user_declined_observation(&action_desc, reason.as_deref(), ctx.redactor)))
                }
            }
}

pub fn redact_json(val: Value, redactor: &Redactor) -> Value {
    match val {
        Value::String(s) => Value::String(redactor.redact(&s)),
        Value::Array(arr) => Value::Array(arr.into_iter().map(|v| redact_json(v, redactor)).collect()),
        Value::Object(map) => Value::Object(map.into_iter().map(|(k, v)| (k, redact_json(v, redactor))).collect()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_person_observations_redact_secrets_and_preserve_fields() {
        let redactor = Redactor::new();
        let denied = format_denied_observation(
            "write .crustagent/CRUSTAGENT.md",
            "Workspace rule files require confirmation (sk-or-v1-1234567890abcdef)",
            &redactor,
        );
        assert_eq!(denied["permitted"], false);
        assert_eq!(denied["denied"], true);
        let obs = denied["observation"].as_str().unwrap();
        assert!(obs.starts_with("You attempted write .crustagent/CRUSTAGENT.md. The environment did not permit it."));
        assert!(obs.contains("[REDACTED]") && !obs.contains("1234567890abcdef"));

        let guided = format_deny_with_guidance_result("rm -rf /tmp/x", "run cargo check instead", &redactor);
        assert!(guided.denied);
        assert_eq!(guided.gate_decision_label, "deny_with_guidance");
        assert!(guided.output["observation"].as_str().unwrap().contains("The user declined it and steered you: run cargo check instead."));
        assert_eq!(format_save_condition_label(true), "saved_condition_permanent");
        assert_eq!(format_save_condition_label(false), "saved_condition_session");
        assert_eq!(format_pending_observation("cargo test"), "You proposed cargo test. The user has not yet confirmed. Awaiting.");
    }
}
