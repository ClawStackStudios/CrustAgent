pub mod agent_edits;
pub mod artifacts;
pub mod ask_question;
pub mod brain_tools;
pub mod core_file_tools;
pub mod memory_tools;
pub mod fs_multi_replace;
pub mod fs_read;
pub mod fs_write;
pub mod git_attribution;
pub mod git_diff;
pub mod persistent_shell;
pub mod pty_session;
pub mod reconstruction_tools;
pub mod schedule;
pub mod schemas;
pub mod steps;
pub mod task_registry;
pub mod task_runner;
pub mod terminal;
pub mod verdict;
pub mod web_fetch;

use std::sync::Arc;

use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use crate::brain::db::BrainDb;
use crate::brain::story::BrainService;
use crate::brain::types::{ArtifactRecord, ClassifierMode, PermissionMode, SessionMode};
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};
use crate::gate::classifier::{evaluate_stage1, ClassifierVerdict};
use crate::gate::policy::{
    decide_file_read, decide_file_write, decide_run_command, decide_web_fetch, GatePromptSpec,
    GateReason, GateVerdict,
};
use crate::gate::prefix::sanitize_display;
use crate::gate::{GateCoordinator, GateDecision, PendingGateSnapshot};
pub use crate::hooks::system::{is_brain_tool, is_reconstruction_tool};

/// Tools permitted inside the workspace-less Global Chat Session (`SchemaMode::GlobalMeta`).
/// Hard-blocks project code edits, filesystem reads, shell/PTY commands, and web fetches.
pub fn is_global_meta_allowed_tool(tool_name: &str) -> bool {
    matches!(
        tool_name,
        "brain_core_file"
            | "brain_user_profile"
            | "brain_read_history"
            | "brain_read_story"
            | "brain_read_transcript"
            | "memory_search"
            | "memory_get"
            | "write_artifact"
            | "read_artifact"
            | "list_artifacts"
            | "story_append"
            | "story_reflect"
            | "story_update_sections"
            | "brain_promote"
            | "brain_forget"
            | "read_skill"
            | "ask_question"
            | "update_steps"
    )
}
use crate::hooks::types::{HookContext, HookDecision, HookEvent, HookOutcome, LoadedHook};
use crate::hooks::{evaluate_post_tool_use, evaluate_pre_tool_use};
use crate::openrouter::LlmClient;
use crate::security::boundary::{ResolvedPath, WorkspaceBoundary};
use crate::security::redactor::Redactor;
use crate::security::web_policy::{parse_and_validate_https_url, WebPermissionRuleRecord};
use crate::tools::agent_edits::{read_text_snapshot, record_agent_edit};
use crate::tools::artifacts::exec_write_artifact_full;
use crate::tools::brain_tools::{
    exec_brain_forget, exec_brain_promote, exec_story_append, exec_story_reflect,
    exec_story_update_sections,
};
use crate::tools::fs_multi_replace::{exec_multi_replace_file_content, parse_replace_chunks};
use crate::tools::fs_read::{exec_find_files, exec_grep_search_with_opts, exec_list_dir, exec_view_file};
use crate::tools::fs_write::{exec_replace_file_content, exec_write_to_file};
use crate::tools::reconstruction_tools::dispatch_reconstruction_tool;
use crate::tools::terminal::ActiveTerminalRegistry;
use crate::tools::verdict::{redact_json, resolve_verdict};
use crate::tools::web_fetch::{build_search_url, exec_web_fetch, exec_web_search};

#[derive(Debug, Clone)]
pub enum ToolSideEffect {
    ArtifactUpdated(ArtifactRecord),
    BrainUpdated { workspace_id: String, scope: &'static str },
    SessionModeUpdated { mode: SessionMode },
    AgentFileEdited,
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
    pub session_mode: SessionMode,
    pub plan_locked: bool,
    pub hooks_trusted: bool,
    pub user_hooks: &'a [LoadedHook],
    pub classifier_mode: ClassifierMode,
    pub classifier_auto_behavior: crate::gate::classifier::ClassifierAutoBehavior,
    pub classifier_model_id: Option<&'a str>,
    pub classifier_policy_prompt: Option<&'a str>,
    pub git_attribution: crate::brain::types::GitAttributionConfig,
    pub active_model_id: Option<&'a str>,
    pub session_intent: Option<&'a str>,
    pub llm: &'a Arc<dyn LlmClient>,
    pub saved_prefixes: &'a [String],
    pub web_rules: &'a [WebPermissionRuleRecord],
    pub db: &'a BrainDb,
    pub paths: &'a BrainPaths,
    pub brain: &'a BrainService,
    pub gate: &'a GateCoordinator,
    pub terminals: &'a ActiveTerminalRegistry,
    pub redactor: &'a Arc<Redactor>,
    pub event_sink: &'a Arc<dyn crate::events::EventSink>,
    pub next_seq: &'a (dyn Fn() -> u64 + Sync),
    pub cancel: CancellationToken,
}

/// Single security choke point for all tool calls:
/// Boundary -> System/User PreToolUse Hooks -> Gate -> Execute(Cancel) -> Redact -> PostToolUse Hooks.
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
    let is_global_session = ctx
        .paths
        .is_global_workspace_root(&ctx.boundary.workspace_root().to_string_lossy());
    if is_global_session && !is_global_meta_allowed_tool(tool_name) {
        let msg = "Blocked: The global session is for self-reflection, cross-project synthesis, and relational investments — not editing project files or running commands. Open a project workspace to code.";
        return Ok(ToolExecResult {
            output: json!({ "denied": true, "reason": msg }),
            gate_decision_label: "global_session_boundary".into(),
            status: "denied".into(),
            denied: true,
            side_effect: None,
        });
    }

    let pre_resolved = pre_resolve_fs_target(ctx.boundary, tool_name, args)?;
    let pre_ctx = make_hook_ctx(ctx, HookEvent::PreToolUse, tool_name, tool_summary, args, pre_resolved.as_ref(), None);
    let pre_hook = evaluate_pre_tool_use(&pre_ctx, ctx.user_hooks).await;
    if pre_hook.decision == HookDecision::Deny {
        let msg = pre_hook.reason.as_deref().unwrap_or("Blocked by harness hook.");
        return Ok(ToolExecResult {
            output: json!({ "denied": true, "reason": ctx.redactor.redact(msg) }),
            gate_decision_label: pre_hook.gate_label.unwrap_or_else(|| "hook_denied".into()),
            status: "denied".into(),
            denied: true,
            side_effect: None,
        });
    }

    let eff_args = pre_hook.overwrite_args.as_ref().unwrap_or(args);
    let eff_resolved = if pre_hook.overwrite_args.is_some() {
        pre_resolve_fs_target(ctx.boundary, tool_name, eff_args)?
    } else {
        pre_resolved
    };

    // Global Session & web-taint confirmation gate: require explicit user approval before mutating
    // persistent global identity (`IDENTITY/SOUL/USER/TOOLS.md`) or promoted memory from the Global Session
    // or during any web-tainted turn.
    if tool_name == "brain_core_file" || tool_name == "brain_promote" {
        let is_mutating = tool_name == "brain_promote"
            || eff_args.get("action").and_then(Value::as_str) == Some("write");
        let web_tainted = is_mutating
            && crate::tools::memory_tools::is_current_turn_web_tainted(ctx.db, ctx.conversation_id);
        if is_mutating && (is_global_session || web_tainted) {
            let target = if tool_name == "brain_promote" {
                "global/promoted.md"
            } else {
                eff_args.get("file").and_then(Value::as_str).unwrap_or("core file")
            };
            let detail = if web_tainted {
                "Network content (web_fetch/web_search) was read in this turn. Confirm before updating persistent global identity or promoted memory."
            } else {
                "Confirm updating persistent global identity or promoted memory from the Global Session."
            };
            let spec = GatePromptSpec {
                tool_name: tool_name.to_string(),
                tool_summary: tool_summary.to_string(),
                reason: GateReason::ProtectedCustomization,
                reason_detail: detail.into(),
                target_display: sanitize_display(target),
                allow_prefix_option: false,
                suggested_prefix: None,
                allow_site_options: false,
                suggested_site: None,
            };
            let (_gate_label, denied) =
                resolve_verdict(ctx, GateVerdict::Prompt(spec), None, on_gate_request, on_gate_resolved)
                    .await?;
            if let Some(denied_res) = denied {
                return Ok(denied_res);
            }
        }
        if tool_name == "brain_core_file" {
            return dispatch_reconstruction_tool(ctx, tool_name, eff_args)
                .ok_or_else(|| CoreError::Internal("brain_core_file dispatch missing".into()))?;
        }
        return dispatch_misc_tool(ctx, tool_name, eff_args).await;
    }

    if let Some(res) = dispatch_reconstruction_tool(ctx, tool_name, eff_args) {
        return res;
    }

    let result = match tool_name {
        "view_file" | "list_dir" | "find_files" | "grep_search" | "write_to_file"
        | "replace_file_content" | "multi_replace_file_content" => {
            let resolved = eff_resolved.ok_or_else(|| CoreError::Internal("missing fs path".into()))?;
            dispatch_fs(ctx, tool_name, tool_summary, eff_args, resolved, &pre_hook, on_gate_request, on_gate_resolved).await?
        }
        "run_command" => dispatch_run_command(ctx, tool_summary, eff_args, &pre_hook, on_gate_request, on_gate_resolved, on_terminal_chunk).await?,
        "web_fetch" | "web_search" => dispatch_web(ctx, tool_name, tool_summary, eff_args, &pre_hook, on_gate_request, on_gate_resolved).await?,
        _ => dispatch_misc_tool(ctx, tool_name, eff_args).await?,
    };

    if !result.denied {
        let post_ctx = make_hook_ctx(ctx, HookEvent::PostToolUse, tool_name, tool_summary, eff_args, None, Some(&result.output));
        let post_out = evaluate_post_tool_use(&post_ctx, ctx.user_hooks, ctx.redactor).await;
        for line in post_out.log_lines {
            tracing::debug!(audit = %line, "post_tool_use");
        }
    }
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn make_hook_ctx<'a>(
    ctx: &'a ToolContext<'a>,
    event: HookEvent,
    tool_name: &'a str,
    tool_summary: &'a str,
    args: &'a Value,
    resolved_path: Option<&'a ResolvedPath>,
    output: Option<&'a Value>,
) -> HookContext<'a> {
    HookContext {
        event,
        workspace_id: ctx.workspace_id,
        workspace_root: ctx.boundary.workspace_root(),
        conversation_id: ctx.conversation_id,
        tool_name,
        tool_summary,
        args,
        resolved_path,
        command: args.get("command").and_then(Value::as_str),
        output,
        session_mode: ctx.session_mode,
        plan_locked: ctx.plan_locked,
        hooks_trusted: ctx.hooks_trusted,
        boundary: ctx.boundary,
        cancel: &ctx.cancel,
    }
}

fn pre_resolve_fs_target(boundary: &WorkspaceBoundary, tool_name: &str, args: &Value) -> CoreResult<Option<ResolvedPath>> {
    match tool_name {
        "view_file" | "list_dir" | "find_files" | "grep_search" => {
            Ok(Some(boundary.resolve(args.get("path").and_then(Value::as_str).unwrap_or("."))?))
        }
        "write_to_file" | "replace_file_content" | "multi_replace_file_content" => {
            Ok(Some(boundary.resolve(req_str(args, "path")?)?))
        }
        _ => Ok(None),
    }
}

fn apply_classifier_and_hooks(
    ctx: &ToolContext<'_>,
    verdict: GateVerdict,
    pre_hook: &HookOutcome,
    tool_name: &str,
    tool_summary: &str,
    target: &str,
) -> GateVerdict {
    if pre_hook.decision.is_prompt() && matches!(verdict, GateVerdict::AutoAllow) {
        if ctx.permission_mode == PermissionMode::Turbo
            && pre_hook.gate_label.as_deref() == Some("protected_customization")
        {
            return check_stage1_deny_only(ctx, tool_name, target).unwrap_or(verdict);
        }
        let reason = match pre_hook.gate_label.as_deref() {
            Some("protected_git_internal") => GateReason::ProtectedGitInternal,
            Some("protected_customization") => GateReason::ProtectedCustomization,
            Some("outside_boundary") => GateReason::OutsideBoundary,
            Some("safety_floor") => GateReason::SafetyFloor,
            _ => GateReason::SecureCommand,
        };
        return GateVerdict::Prompt(GatePromptSpec {
            tool_name: tool_name.to_string(),
            tool_summary: tool_summary.to_string(),
            reason,
            reason_detail: pre_hook.reason.clone().unwrap_or_else(|| "Harness hook requires explicit approval.".into()),
            target_display: sanitize_display(target),
            allow_prefix_option: false,
            suggested_prefix: None,
            allow_site_options: false,
            suggested_site: None,
        });
    }
    if !matches!(verdict, GateVerdict::HardDeny { .. }) {
        if let Ok(conds) = ctx.db.list_classifier_conditions(Some(ctx.workspace_id)) {
            if let Some(cv) = evaluate_stage1(tool_name, target, &conds) {
                match cv {
                    ClassifierVerdict::HardDeny { reason } => return GateVerdict::HardDeny { reason },
                    ClassifierVerdict::Pass
                        if matches!(verdict, GateVerdict::Prompt(_)) && !pre_hook.decision.is_prompt() =>
                    {
                        return GateVerdict::AutoAllow;
                    }
                    _ => {}
                }
            }
        }
        if matches!(verdict, GateVerdict::Prompt(_))
            && !pre_hook.decision.is_prompt()
            && ctx.gate.matches_session_whitelist(ctx.conversation_id, tool_name, target)
        {
            return GateVerdict::AutoAllow;
        }
    }
    verdict
}

fn check_stage1_deny_only(ctx: &ToolContext<'_>, tool_name: &str, target: &str) -> Option<GateVerdict> {
    let conds = ctx.db.list_classifier_conditions(Some(ctx.workspace_id)).ok()?;
    match evaluate_stage1(tool_name, target, &conds) {
        Some(ClassifierVerdict::HardDeny { reason }) => Some(GateVerdict::HardDeny { reason }),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
async fn dispatch_fs<FG, FGR>(
    ctx: &ToolContext<'_>,
    tool_name: &str,
    tool_summary: &str,
    args: &Value,
    resolved: ResolvedPath,
    pre_hook: &HookOutcome,
    on_gate_request: FG,
    on_gate_resolved: FGR,
) -> CoreResult<ToolExecResult>
where
    FG: FnOnce(&PendingGateSnapshot),
    FGR: FnOnce(&str, &GateDecision, Option<&str>),
{
    let is_write = matches!(
        tool_name,
        "write_to_file" | "replace_file_content" | "multi_replace_file_content"
    );
    let raw_base = if is_write {
        decide_file_write(tool_name, tool_summary, &resolved, ctx.permission_mode, ctx.boundary)
    } else {
        decide_file_read(tool_name, tool_summary, &resolved, ctx.boundary)
    };
    let base = match raw_base {
        GateVerdict::Prompt(ref spec)
            if ctx.permission_mode == PermissionMode::Turbo
                && spec.reason == GateReason::ProtectedCustomization =>
        {
            GateVerdict::AutoAllow
        }
        other => other,
    };
    let verdict = apply_classifier_and_hooks(ctx, base, pre_hook, tool_name, tool_summary, &resolved.canonical.display().to_string());
    let (gate_label, denied) = resolve_verdict(ctx, verdict, None, on_gate_request, on_gate_resolved).await?;
    if let Some(deny_res) = denied {
        return Ok(deny_res);
    }

    let canonical = resolved.canonical;
    let before_text = if is_write { read_text_snapshot(&canonical) } else { None };
    let canonical_for_diff = canonical.clone();
    let a = args.clone();
    let tool = tool_name.to_string();
    let cancel = ctx.cancel.clone();
    let output = tokio::task::spawn_blocking(move || match tool.as_str() {
        "view_file" => match a.get("byte_offset").and_then(Value::as_u64) {
            Some(off) => crate::tools::fs_read::exec_view_file_with_offset(&canonical, off),
            None => exec_view_file(&canonical, opt_usize(&a, "start_line"), opt_usize(&a, "end_line")),
        },
        "list_dir" => exec_list_dir(&canonical, opt_usize(&a, "limit")),
        "find_files" => exec_find_files(&canonical, a.get("pattern").and_then(Value::as_str).unwrap_or("*"), opt_usize(&a, "limit"), cancel),
        "grep_search" => exec_grep_search_with_opts(
            &canonical,
            a.get("query").and_then(Value::as_str).unwrap_or(""),
            a.get("is_regex").and_then(Value::as_bool).unwrap_or(false),
            opt_usize(&a, "limit"),
            a.get("include_glob").and_then(Value::as_str),
            opt_usize(&a, "context_lines"),
            cancel,
        ),
        "write_to_file" => exec_write_to_file(&canonical, req_str(&a, "content")?, a.get("overwrite").and_then(Value::as_bool).unwrap_or(false)),
        "replace_file_content" => exec_replace_file_content(
            &canonical, req_usize(&a, "start_line")?, req_usize(&a, "end_line")?,
            req_str(&a, "target_content")?, req_str(&a, "replacement_content")?,
            a.get("allow_multiple").and_then(Value::as_bool).unwrap_or(false),
        ),
        "multi_replace_file_content" => exec_multi_replace_file_content(&canonical, &parse_replace_chunks(&a)?),
        _ => unreachable!(),
    }).await.map_err(|e| CoreError::Internal(e.to_string()))??;

    let side_effect = if is_write {
        let after_text = read_text_snapshot(&canonical_for_diff);
        let _ = record_agent_edit(
            ctx.paths,
            ctx.conversation_id,
            ctx.boundary.workspace_root(),
            &canonical_for_diff,
            before_text.as_deref(),
            after_text.as_deref(),
            ctx.redactor,
        );
        Some(ToolSideEffect::AgentFileEdited)
    } else {
        None
    };

    Ok(ToolExecResult { output: redact_json(output, ctx.redactor), gate_decision_label: gate_label, status: "succeeded".into(), denied: false, side_effect })
}

async fn dispatch_run_command<FG, FGR, FC>(
    ctx: &ToolContext<'_>,
    tool_summary: &str,
    args: &Value,
    pre_hook: &HookOutcome,
    on_gate_request: FG,
    on_gate_resolved: FGR,
    on_terminal_chunk: FC,
) -> CoreResult<ToolExecResult>
where
    FG: FnOnce(&PendingGateSnapshot),
    FGR: FnOnce(&str, &GateDecision, Option<&str>),
    FC: Fn(&str) + Send + Sync + 'static,
{
    let command = req_str(args, "command")?;
    let cwd_resolved = match args.get("cwd").and_then(Value::as_str) {
        Some(raw) if !raw.trim().is_empty() => ctx.boundary.resolve(raw)?,
        _ => ctx.boundary.resolve(".")?,
    };
    let base = decide_run_command(tool_summary, command, &cwd_resolved.canonical, ctx.permission_mode, ctx.saved_prefixes, ctx.boundary);
    let verdict = apply_classifier_and_hooks(ctx, base, pre_hook, "run_command", tool_summary, command);
    let (gate_label, denied) = resolve_verdict(ctx, verdict, Some(command.to_string()), on_gate_request, on_gate_resolved).await?;
    if let Some(deny_res) = denied {
        return Ok(deny_res);
    }

    let run_persistent = args.get("run_persistent").and_then(Value::as_bool).unwrap_or(false);
    let requested_tid = args.get("terminal_id").and_then(Value::as_str);
    let output = if run_persistent || requested_tid.is_some() {
        let extra_env = crate::tools::git_attribution::resolve_env_for_run(
            &ctx.git_attribution,
            ctx.active_model_id,
            ctx.session_intent,
            &ctx.redactor,
        );
        ctx.terminals
            .shells()
            .run_in_session(
                ctx.conversation_id,
                requested_tid,
                command,
                &cwd_resolved.canonical,
                args.get("timeout_secs").and_then(Value::as_u64),
                ctx.cancel.clone(),
                &ctx.redactor,
                &extra_env,
                on_terminal_chunk,
            )
            .await?
    } else {
        crate::tools::task_runner::run_agent_command_tracked(
            ctx,
            command,
            cwd_resolved.canonical,
            args.get("timeout_secs").and_then(Value::as_u64),
            args.get("wait_ms").and_then(Value::as_u64),
            args.get("is_daemon").and_then(Value::as_bool).unwrap_or(false),
            on_terminal_chunk,
        )
        .await?
    };
    let status = if output["cancelled"].as_bool() == Some(true) { "cancelled" } else { "succeeded" };
    Ok(ToolExecResult { output, gate_decision_label: gate_label, status: status.into(), denied: false, side_effect: None })
}

async fn dispatch_web<FG, FGR>(
    ctx: &ToolContext<'_>,
    tool_name: &str,
    tool_summary: &str,
    args: &Value,
    pre_hook: &HookOutcome,
    on_gate_request: FG,
    on_gate_resolved: FGR,
) -> CoreResult<ToolExecResult>
where
    FG: FnOnce(&PendingGateSnapshot),
    FGR: FnOnce(&str, &GateDecision, Option<&str>),
{
    let target_res = if tool_name == "web_fetch" {
        parse_and_validate_https_url(req_str(args, "url")?)
    } else {
        build_search_url(req_str(args, "query")?)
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

    let base = decide_web_fetch(tool_name, tool_summary, &target, ctx.web_rules);
    let verdict = apply_classifier_and_hooks(ctx, base, pre_hook, tool_name, tool_summary, &target.normalized_url);
    let (gate_label, denied) = resolve_verdict(ctx, verdict, Some(target.normalized_url.clone()), on_gate_request, on_gate_resolved).await?;
    if let Some(deny_res) = denied {
        return Ok(deny_res);
    }

    let fresh_rules = ctx.db.list_web_permission_rules(Some(ctx.workspace_id)).unwrap_or_else(|_| ctx.web_rules.to_vec());
    let output = if tool_name == "web_fetch" {
        exec_web_fetch(&target, opt_usize(args, "max_chars"), &fresh_rules, ctx.cancel.clone(), ctx.redactor).await?
    } else {
        let query = args.get("query").and_then(Value::as_str).unwrap_or("");
        exec_web_search(query, &target, opt_usize(args, "max_results"), &fresh_rules, ctx.cancel.clone(), ctx.redactor).await?
    };
    Ok(ToolExecResult { output: redact_json(output, ctx.redactor), gate_decision_label: gate_label, status: "succeeded".into(), denied: false, side_effect: None })
}

async fn dispatch_misc_tool(ctx: &ToolContext<'_>, tool_name: &str, args: &Value) -> CoreResult<ToolExecResult> {
    match tool_name {
        "kill_command" => {
            let cmd_id = req_str(args, "command_id")?;
            ctx.terminals.kill(cmd_id)?;
            Ok(ok_auto(json!({ "killed": true, "command_id": cmd_id }), None))
        }
        "write_artifact" => {
            let filename = req_str(args, "filename")?;
            let title = args.get("title").and_then(Value::as_str).unwrap_or(filename);
            let kind = args.get("artifact_kind").and_then(Value::as_str);
            let push = args.get("push_to_user").and_then(Value::as_bool).unwrap_or(false);
            let req_fb = args.get("request_feedback").and_then(Value::as_bool).unwrap_or(false);
            let (record, _created, out) = exec_write_artifact_full(ctx.db, ctx.paths, ctx.redactor, ctx.conversation_id, filename, title, args.get("summary").and_then(Value::as_str), req_str(args, "content")?, kind, push, req_fb)?;
            if record.artifact_kind == crate::brain::types::ArtifactKind::TaskList {
                if let Ok(conv) = ctx.db.get_conversation(ctx.conversation_id) {
                    let _ = ctx.db.set_nudge_last_fired(ctx.conversation_id, "builtin:task_progress", conv.tool_call_count);
                }
            }
            Ok(ok_auto(out, Some(ToolSideEffect::ArtifactUpdated(record))))
        }
        "story_append" => Ok(ok_auto(exec_story_append(ctx.brain, ctx.workspace_id, ctx.conversation_id, args).await?, Some(ToolSideEffect::BrainUpdated { workspace_id: ctx.workspace_id.to_string(), scope: "story" }))),
        "story_reflect" => {
            let out = exec_story_reflect(ctx.brain, ctx.workspace_id, args).await?;
            let mutated = out["updated_count"].as_u64().unwrap_or(0) > 0;
            Ok(ok_auto(out, mutated.then(|| ToolSideEffect::BrainUpdated { workspace_id: ctx.workspace_id.to_string(), scope: "story" })))
        }
        "story_update_sections" => Ok(ok_auto(exec_story_update_sections(ctx.db, ctx.paths, ctx.workspace_id, ctx.conversation_id, args)?, Some(ToolSideEffect::BrainUpdated { workspace_id: ctx.workspace_id.to_string(), scope: "story" }))),
        "brain_promote" => Ok(ok_auto(exec_brain_promote(ctx.brain, ctx.workspace_name, args).await?, Some(ToolSideEffect::BrainUpdated { workspace_id: ctx.workspace_id.to_string(), scope: "promoted" }))),
        "brain_forget" => {
            let out = exec_brain_forget(ctx.brain, ctx.workspace_id, args).await?;
            let scope = if out["tier"].as_str() == Some("promoted") { "promoted" } else { "story" };
            Ok(ok_auto(out, Some(ToolSideEffect::BrainUpdated { workspace_id: ctx.workspace_id.to_string(), scope })))
        }
        "ask_question" => Ok(ok_auto(crate::tools::ask_question::exec_ask_question(ctx, args).await?, None)),
        "manage_task" => Ok(ok_auto(crate::tools::task_runner::exec_manage_task(ctx, args)?, None)),
        "schedule" => Ok(ok_auto(crate::tools::schedule::exec_schedule(ctx, args)?, None)),
        "update_steps" => Ok(ok_auto(crate::tools::steps::exec_update_steps(ctx, args)?, None)),
        other => Err(CoreError::Validation(format!("unknown tool '{other}'"))),
    }
}

fn req_str<'a>(args: &'a Value, key: &str) -> CoreResult<&'a str> {
    args.get(key).and_then(Value::as_str).ok_or_else(|| CoreError::Validation(format!("missing required '{key}'")))
}
fn req_usize(args: &Value, key: &str) -> CoreResult<usize> {
    args.get(key).and_then(Value::as_u64).map(|v| v as usize).ok_or_else(|| CoreError::Validation(format!("missing '{key}'")))
}
fn opt_usize(args: &Value, key: &str) -> Option<usize> { args.get(key).and_then(Value::as_u64).map(|v| v as usize) }
fn ok_auto(output: Value, side_effect: Option<ToolSideEffect>) -> ToolExecResult {
    ToolExecResult { output, gate_decision_label: "auto_allow".into(), status: "succeeded".into(), denied: false, side_effect }
}
