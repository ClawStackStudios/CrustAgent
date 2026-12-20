use serde_json::{json, Value};

use crate::automations::CreateAutomationInput;
use crate::error::{CoreError, CoreResult};
use crate::tools::ToolContext;

/// Built-in `schedule` tool allowing the agent (e.g. via "Create with Prompt" / "Set up in chat")
/// to list, create, pause, resume, or delete workspace-scoped recurring automations.
pub fn exec_schedule(ctx: &ToolContext<'_>, args: &Value) -> CoreResult<Value> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .ok_or_else(|| CoreError::Validation("missing required 'action'".into()))?;

    match action {
        "list" => {
            let list = ctx.db.list_automations(Some(ctx.workspace_id))?;
            Ok(json!({ "automations": list }))
        }
        "create" => {
            let name = req_str(args, "name")?;
            let prompt = req_str(args, "prompt")?;
            let cadence = args.get("cadence").and_then(Value::as_str).unwrap_or("daily");
            let time_hhmm = args.get("time_hhmm").and_then(Value::as_str).map(str::to_string);
            let cron_expr = args.get("cron_expr").and_then(Value::as_str).map(str::to_string);
            let conv_mode = args
                .get("conversation_mode")
                .and_then(Value::as_str)
                .unwrap_or("same");
            let target_conv = if conv_mode == "same" {
                Some(ctx.conversation_id.to_string())
            } else {
                None
            };
            let created = ctx.db.create_automation(&CreateAutomationInput {
                workspace_id: ctx.workspace_id.to_string(),
                name: name.to_string(),
                prompt: prompt.to_string(),
                model_id: args.get("model_id").and_then(Value::as_str).map(str::to_string),
                conversation_mode: Some(conv_mode.to_string()),
                target_conversation_id: target_conv,
                cadence: cadence.to_string(),
                time_hhmm,
                cron_expr,
                enabled: Some(args.get("enabled").and_then(Value::as_bool).unwrap_or(true)),
            })?;
            Ok(json!({ "automation": created }))
        }
        "pause" => {
            let id = req_str(args, "automation_id")?;
            ensure_same_workspace(ctx, id)?;
            let updated = ctx.db.set_automation_enabled(id, false)?;
            Ok(json!({ "automation": updated }))
        }
        "resume" => {
            let id = req_str(args, "automation_id")?;
            ensure_same_workspace(ctx, id)?;
            let updated = ctx.db.set_automation_enabled(id, true)?;
            Ok(json!({ "automation": updated }))
        }
        "delete" => {
            let id = req_str(args, "automation_id")?;
            ensure_same_workspace(ctx, id)?;
            let deleted = ctx.db.delete_automation(id)?;
            Ok(json!({ "deleted": deleted, "automation_id": id }))
        }
        other => Err(CoreError::Validation(format!(
            "unsupported schedule action '{other}' (expected list, create, pause, resume, delete)"
        ))),
    }
}

fn ensure_same_workspace(ctx: &ToolContext<'_>, automation_id: &str) -> CoreResult<()> {
    let existing = ctx.db.get_automation(automation_id)?;
    if existing.workspace_id != ctx.workspace_id {
        return Err(CoreError::NotFound(format!("automation '{automation_id}'")));
    }
    Ok(())
}

fn req_str<'a>(args: &'a Value, key: &str) -> CoreResult<&'a str> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| CoreError::Validation(format!("missing required '{key}'")))
}
