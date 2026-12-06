pub mod artifacts;
pub mod brain_tools;
pub mod fs_read;
pub mod fs_write;
pub mod schemas;
pub mod terminal;
pub mod web_fetch;

use std::sync::Arc;

use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use crate::brain::db::BrainDb;
use crate::brain::story::BrainService;
use crate::brain::types::{ArtifactRecord, PermissionMode};
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};
use crate::gate::policy::{
    decide_file_read, decide_file_write, decide_run_command, decide_web_fetch, GateVerdict,
};
use crate::gate::{GateCoordinator, GateDecision, PendingGateSnapshot};
use crate::security::boundary::WorkspaceBoundary;
use crate::security::redactor::Redactor;
use crate::security::web_policy::{parse_and_validate_https_url, WebPermissionRuleRecord};
use crate::tools::artifacts::exec_write_artifact;
use crate::tools::brain_tools::{
    exec_brain_forget, exec_brain_promote, exec_story_append, exec_story_reflect,
};
use crate::tools::fs_read::{exec_find_files, exec_grep_search, exec_list_dir, exec_view_file};
use crate::tools::fs_write::{exec_replace_file_content, exec_write_to_file};
use crate::tools::terminal::{exec_run_command, ActiveTerminalRegistry};
use crate::tools::web_fetch::{build_search_url, exec_web_fetch, exec_web_search};

#[derive(Debug, Clone)]
pub enum ToolSideEffect {
    ArtifactUpdated(ArtifactRecord),
    BrainUpdated { workspace_id: String, scope: &'static str },
}

#[derive(Debug, Clone)]
pub struct ToolExecResult {
    pub output: Value,
    pub gate_decision_label: String,
    pub status: String,
    pub denied: bool,
    pub side_effect: Option<ToolSideEffect>,
}

pub struct ToolContext<'a> {
    pub workspace_id: &'a str,
    pub workspace_name: &'a str,
    pub conversation_id: &'a str,
    pub turn_id: &'a str,
    pub tool_run_id: &'a str,
    pub boundary: &'a WorkspaceBoundary,
    pub permission_mode: PermissionMode,
    pub saved_prefixes: &'a [String],
    pub web_rules: &'a [WebPermissionRuleRecord],
    pub db: &'a BrainDb,
    pub paths: &'a BrainPaths,
    pub brain: &'a BrainService,
    pub gate: &'a GateCoordinator,
    pub terminals: &'a ActiveTerminalRegistry,
    pub redactor: &'a Arc<Redactor>,
    pub cancel: CancellationToken,
}

pub fn is_brain_tool(name: &str) -> bool {
    matches!(
        name,
        "story_append" | "story_reflect" | "brain_promote" | "brain_forget"
    )
}

/// Single security choke point for all tool calls:
/// Validate -> Boundary -> Gate -> Execute(Cancel) -> Redact.
pub async fn dispatch_tool<FG, FGR, FC>(
    ctx: &ToolContext<'_>,
    tool_name: &str,
    tool_summary: &str,
    args: &Value,
    on_gate_request: FG,
    on_gate_resolved: FGR,
    on_terminal_chunk: FC,
) -> CoreResult<ToolExecResult>
where
    FG: FnOnce(&PendingGateSnapshot),
    FGR: FnOnce(&str, &GateDecision, Option<&str>),
    FC: Fn(&str) + Send + Sync + 'static,
{
    match tool_name {
        "view_file" | "list_dir" | "find_files" | "grep_search" => {
            let raw_path = args.get("path").and_then(Value::as_str).unwrap_or(".");
            let resolved = ctx.boundary.resolve(raw_path)?;
            let verdict = decide_file_read(tool_name, tool_summary, &resolved, ctx.boundary);
            let (gate_label, denied) =
                resolve_verdict(ctx, verdict, None, on_gate_request, on_gate_resolved).await?;
            if let Some(deny_res) = denied {
                return Ok(deny_res);
            }

            let canonical = resolved.canonical.clone();
            let args_clone = args.clone();
            let tool = tool_name.to_string();
            let cancel = ctx.cancel.clone();
            let output = tokio::task::spawn_blocking(move || match tool.as_str() {
                "view_file" => exec_view_file(
                    &canonical,
                    args_clone.get("start_line").and_then(Value::as_u64).map(|v| v as usize),
                    args_clone.get("end_line").and_then(Value::as_u64).map(|v| v as usize),
                ),
                "list_dir" => exec_list_dir(
                    &canonical,
                    args_clone.get("limit").and_then(Value::as_u64).map(|v| v as usize),
                ),
                "find_files" => {
                    let pat = args_clone.get("pattern").and_then(Value::as_str).unwrap_or("*");
                    exec_find_files(
                        &canonical,
                        pat,
                        args_clone.get("limit").and_then(Value::as_u64).map(|v| v as usize),
                        cancel,
                    )
                }
                "grep_search" => {
                    let q = args_clone.get("query").and_then(Value::as_str).unwrap_or("");
                    let is_re = args_clone.get("is_regex").and_then(Value::as_bool).unwrap_or(false);
                    exec_grep_search(
                        &canonical,
                        q,
                        is_re,
                        args_clone.get("limit").and_then(Value::as_u64).map(|v| v as usize),
                        cancel,
                    )
                }
                _ => unreachable!(),
            })
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))??;

            Ok(ToolExecResult {
                output: redact_json(output, ctx.redactor),
                gate_decision_label: gate_label,
                status: "succeeded".into(),
                denied: false,
                side_effect: None,
            })
        }

        "write_to_file" | "replace_file_content" => {
            let raw_path = args
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| CoreError::Validation("missing required 'path'".into()))?;
            let resolved = ctx.boundary.resolve(raw_path)?;
            let verdict = decide_file_write(tool_name, tool_summary, &resolved, ctx.boundary);
            let (gate_label, denied) =
                resolve_verdict(ctx, verdict, None, on_gate_request, on_gate_resolved).await?;
            if let Some(deny_res) = denied {
                return Ok(deny_res);
            }

            let canonical = resolved.canonical.clone();
            let args_clone = args.clone();
            let tool = tool_name.to_string();
            let output = tokio::task::spawn_blocking(move || match tool.as_str() {
                "write_to_file" => {
                    let content = args_clone
                        .get("content")
                        .and_then(Value::as_str)
                        .ok_or_else(|| CoreError::Validation("missing required 'content'".into()))?;
                    let overwrite = args_clone
                        .get("overwrite")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    exec_write_to_file(&canonical, content, overwrite)
                }
                "replace_file_content" => {
                    let start = args_clone
                        .get("start_line")
                        .and_then(Value::as_u64)
                        .ok_or_else(|| CoreError::Validation("missing 'start_line'".into()))?
                        as usize;
                    let end = args_clone
                        .get("end_line")
                        .and_then(Value::as_u64)
                        .ok_or_else(|| CoreError::Validation("missing 'end_line'".into()))?
                        as usize;
                    let target = args_clone
                        .get("target_content")
                        .and_then(Value::as_str)
                        .ok_or_else(|| CoreError::Validation("missing 'target_content'".into()))?;
                    let repl = args_clone
                        .get("replacement_content")
                        .and_then(Value::as_str)
                        .ok_or_else(|| {
                            CoreError::Validation("missing 'replacement_content'".into())
                        })?;
                    let allow_multi = args_clone
                        .get("allow_multiple")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    exec_replace_file_content(&canonical, start, end, target, repl, allow_multi)
                }
                _ => unreachable!(),
            })
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))??;

            Ok(ToolExecResult {
                output: redact_json(output, ctx.redactor),
                gate_decision_label: gate_label,
                status: "succeeded".into(),
                denied: false,
                side_effect: None,
            })
        }

        "run_command" => {
            let command = args
                .get("command")
                .and_then(Value::as_str)
                .ok_or_else(|| CoreError::Validation("missing required 'command'".into()))?;
            let cwd_resolved = match args.get("cwd").and_then(Value::as_str) {
                Some(raw_cwd) if !raw_cwd.trim().is_empty() => ctx.boundary.resolve(raw_cwd)?,
                _ => ctx.boundary.resolve(".")?,
            };
            let verdict = decide_run_command(
                tool_summary,
                command,
                &cwd_resolved.canonical,
                ctx.permission_mode,
                ctx.saved_prefixes,
                ctx.boundary,
            );
            let (gate_label, denied) = resolve_verdict(
                ctx,
                verdict,
                Some(command.to_string()),
                on_gate_request,
                on_gate_resolved,
            )
            .await?;
            if let Some(deny_res) = denied {
                return Ok(deny_res);
            }

            let timeout_secs = args.get("timeout_secs").and_then(Value::as_u64);
            let output = exec_run_command(
                command,
                &cwd_resolved.canonical,
                timeout_secs,
                ctx.cancel.clone(),
                ctx.terminals,
                ctx.redactor,
                on_terminal_chunk,
            )
            .await?;
            let status = if output["cancelled"].as_bool() == Some(true) {
                "cancelled"
            } else {
                "succeeded"
            };
            Ok(ToolExecResult {
                output,
                gate_decision_label: gate_label,
                status: status.into(),
                denied: false,
                side_effect: None,
            })
        }

        "kill_command" => {
            let cmd_id = args
                .get("command_id")
                .and_then(Value::as_str)
                .ok_or_else(|| CoreError::Validation("missing 'command_id'".into()))?;
            ctx.terminals.kill(cmd_id)?;
            Ok(ToolExecResult {
                output: json!({ "killed": true, "command_id": cmd_id }),
                gate_decision_label: "auto_allow".into(),
                status: "succeeded".into(),
                denied: false,
                side_effect: None,
            })
        }

        "write_artifact" => {
            let filename = args
                .get("filename")
                .and_then(Value::as_str)
                .ok_or_else(|| CoreError::Validation("missing 'filename'".into()))?;
            let title = args.get("title").and_then(Value::as_str).unwrap_or(filename);
            let content = args
                .get("content")
                .and_then(Value::as_str)
                .ok_or_else(|| CoreError::Validation("missing 'content'".into()))?;
            let (record, _created, out) = exec_write_artifact(
                ctx.db,
                ctx.paths,
                ctx.redactor,
                ctx.conversation_id,
                filename,
                title,
                content,
            )?;
            Ok(ToolExecResult {
                output: out,
                gate_decision_label: "auto_allow".into(),
                status: "succeeded".into(),
                denied: false,
                side_effect: Some(ToolSideEffect::ArtifactUpdated(record)),
            })
        }

        "story_append" => {
            let out = exec_story_append(ctx.brain, ctx.workspace_id, args).await?;
            Ok(ToolExecResult {
                output: out,
                gate_decision_label: "auto_allow".into(),
                status: "succeeded".into(),
                denied: false,
                side_effect: Some(ToolSideEffect::BrainUpdated {
                    workspace_id: ctx.workspace_id.to_string(),
                    scope: "story",
                }),
            })
        }

        "story_reflect" => {
            let out = exec_story_reflect(ctx.brain, ctx.workspace_id, args).await?;
            let mutated = out["updated_count"].as_u64().unwrap_or(0) > 0;
            Ok(ToolExecResult {
                output: out,
                gate_decision_label: "auto_allow".into(),
                status: "succeeded".into(),
                denied: false,
                side_effect: mutated.then(|| ToolSideEffect::BrainUpdated {
                    workspace_id: ctx.workspace_id.to_string(),
                    scope: "story",
                }),
            })
        }

        "brain_promote" => {
            let out = exec_brain_promote(ctx.brain, ctx.workspace_name, args).await?;
            Ok(ToolExecResult {
                output: out,
                gate_decision_label: "auto_allow".into(),
                status: "succeeded".into(),
                denied: false,
                side_effect: Some(ToolSideEffect::BrainUpdated {
                    workspace_id: ctx.workspace_id.to_string(),
                    scope: "promoted",
                }),
            })
        }

        "brain_forget" => {
            let out = exec_brain_forget(ctx.brain, ctx.workspace_id, args).await?;
            let scope = if out["tier"].as_str() == Some("promoted") {
                "promoted"
            } else {
                "story"
            };
            Ok(ToolExecResult {
                output: out,
                gate_decision_label: "auto_allow".into(),
                status: "succeeded".into(),
                denied: false,
                side_effect: Some(ToolSideEffect::BrainUpdated {
                    workspace_id: ctx.workspace_id.to_string(),
                    scope,
                }),
            })
        }

        "web_fetch" | "web_search" => {
            let target_res = if tool_name == "web_fetch" {
                let raw_url = args
                    .get("url")
                    .and_then(Value::as_str)
                    .ok_or_else(|| CoreError::Validation("missing required 'url'".into()))?;
                parse_and_validate_https_url(raw_url)
            } else {
                let query = args
                    .get("query")
                    .and_then(Value::as_str)
                    .ok_or_else(|| CoreError::Validation("missing required 'query'".into()))?;
                build_search_url(query)
            };

            let target = match target_res {
                Ok(t) => t,
                Err(CoreError::BoundaryViolation(reason)) => {
                    return Ok(ToolExecResult {
                        output: json!({ "denied": true, "reason": ctx.redactor.redact(&reason) }),
                        gate_decision_label: "hard_blocked".into(),
                        status: "denied".into(),
                        denied: true,
                        side_effect: None,
                    });
                }
                Err(e) => return Err(e),
            };

            let verdict = decide_web_fetch(tool_name, tool_summary, &target, ctx.web_rules);
            let (gate_label, denied) = resolve_verdict(
                ctx,
                verdict,
                Some(target.normalized_url.clone()),
                on_gate_request,
                on_gate_resolved,
            )
            .await?;
            if let Some(deny_res) = denied {
                return Ok(deny_res);
            }

            let fresh_rules = ctx
                .db
                .list_web_permission_rules(Some(ctx.workspace_id))
                .unwrap_or_else(|_| ctx.web_rules.to_vec());
            let output = if tool_name == "web_fetch" {
                let max_chars = args.get("max_chars").and_then(Value::as_u64).map(|v| v as usize);
                exec_web_fetch(&target, max_chars, &fresh_rules, ctx.cancel.clone(), ctx.redactor)
                    .await?
            } else {
                let query = args.get("query").and_then(Value::as_str).unwrap_or("");
                let max_results =
                    args.get("max_results").and_then(Value::as_u64).map(|v| v as usize);
                exec_web_search(
                    query,
                    &target,
                    max_results,
                    &fresh_rules,
                    ctx.cancel.clone(),
                    ctx.redactor,
                )
                .await?
            };

            Ok(ToolExecResult {
                output: redact_json(output, ctx.redactor),
                gate_decision_label: gate_label,
                status: "succeeded".into(),
                denied: false,
                side_effect: None,
            })
        }

        other => Err(CoreError::Validation(format!("unknown tool '{other}'"))),
    }
}

async fn resolve_verdict<FG, FGR>(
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

fn redact_json(val: Value, redactor: &Redactor) -> Value {
    match val {
        Value::String(s) => Value::String(redactor.redact(&s)),
        Value::Array(arr) => Value::Array(arr.into_iter().map(|v| redact_json(v, redactor)).collect()),
        Value::Object(map) => Value::Object(
            map.into_iter()
                .map(|(k, v)| (k, redact_json(v, redactor)))
                .collect(),
        ),
        other => other,
    }
}
