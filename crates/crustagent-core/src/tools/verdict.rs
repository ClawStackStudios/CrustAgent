use serde_json::{json, Value};

use crate::error::CoreResult;
use crate::gate::policy::GateVerdict;
use crate::gate::{GateDecision, PendingGateSnapshot};
use crate::security::redactor::Redactor;
use crate::tools::{ToolContext, ToolExecResult};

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
        GateVerdict::HardDeny { reason } => Ok((
            "hard_blocked".into(),
            Some(ToolExecResult {
                output: json!({ "denied": true, "reason": ctx.redactor.redact(&reason) }),
                gate_decision_label: "hard_blocked".into(),
                status: "denied".into(),
                denied: true,
                side_effect: None,
            }),
        )),
        GateVerdict::Prompt(spec) => {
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
                    let msg = format!("User permanently denied site '{pattern}'");
                    Ok((
                        "always_deny_site".into(),
                        Some(ToolExecResult {
                            output: json!({ "denied": true, "reason": ctx.redactor.redact(&msg) }),
                            gate_decision_label: "always_deny_site".into(),
                            status: "denied".into(),
                            denied: true,
                            side_effect: None,
                        }),
                    ))
                }
                GateDecision::Deny { reason } => {
                    on_gate_resolved(&gate_id, &decision, None);
                    let msg = reason
                        .as_deref()
                        .filter(|s| !s.trim().is_empty())
                        .unwrap_or("User denied tool execution");
                    Ok((
                        "denied".into(),
                        Some(ToolExecResult {
                            output: json!({ "denied": true, "reason": ctx.redactor.redact(msg) }),
                            gate_decision_label: "denied".into(),
                            status: "denied".into(),
                            denied: true,
                            side_effect: None,
                        }),
                    ))
                }
            }
        }
    }
}

pub fn redact_json(val: Value, redactor: &Redactor) -> Value {
    match val {
        Value::String(s) => Value::String(redactor.redact(&s)),
        Value::Array(arr) => {
            Value::Array(arr.into_iter().map(|v| redact_json(v, redactor)).collect())
        }
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| (k, redact_json(v, redactor)))
                .collect(),
        ),
        other => other,
    }
}
