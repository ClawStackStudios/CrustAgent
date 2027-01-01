use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::brain::customizations::load_skill_by_name;
use crate::brain::db::BrainDb;
use crate::brain::history::{
    read_history_filtered, resolve_effective_user_profile, upsert_history_entry, write_user_profile,
    HistoryEntry,
};
use crate::brain::session_story::{
    ensure_session_story_initialized, read_session_story, update_session_story_sections,
};
use crate::brain::transcript::{read_transcript_step, read_transcript_tail};
use crate::brain::types::SessionMode;
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};
use crate::tools::artifacts::validate_artifact_filename;

/// Verify that `target_conv_id` belongs to the active `workspace_id` (Option A: Workspace-Scoped Auto-Allow,
/// strict cross-workspace isolation).
fn verify_same_workspace(
    db: &BrainDb,
    active_workspace_id: &str,
    target_conv_id: &str,
    allow_cross_workspace: bool,
) -> CoreResult<()> {
    let conv = db.get_conversation(target_conv_id)?;
    if !allow_cross_workspace && conv.workspace_id != active_workspace_id {
        return Err(CoreError::BoundaryViolation(format!(
            "conversation '{target_conv_id}' belongs to a different workspace"
        )));
    }
    Ok(())
}

pub fn exec_brain_enter_reconstruction(
    db: &BrainDb,
    conv_id: &str,
    args: &Value,
) -> CoreResult<Value> {
    let intent = args
        .get("intent")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let updated =
        db.set_conversation_session_mode(conv_id, SessionMode::ReconstructionLocked, intent)?;
    Ok(json!({
        "session_mode": updated.session_mode,
        "session_intent": updated.session_intent,
        "message": "Entered reconstruction_locked mode. Complete backward walk (Story -> Artifacts -> Transcript tail) and output '## Context Reconstruction' before workspace actions."
    }))
}

pub fn exec_brain_read_history(
    paths: &BrainPaths,
    workspace_id: &str,
    args: &Value,
) -> CoreResult<Value> {
    let workspace_only = args
        .get("workspace_only")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let user_name = args.get("user_name").and_then(Value::as_str);
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .map(|n| (n as usize).clamp(1, 50))
        .unwrap_or(20);

    let ws_filter = if workspace_only {
        Some(workspace_id)
    } else {
        None
    };
    let entries = read_history_filtered(paths, ws_filter, user_name, limit)?;
    Ok(json!({
        "count": entries.len(),
        "entries": entries
    }))
}

pub fn exec_brain_user_profile(
    db: &BrainDb,
    paths: &BrainPaths,
    workspace_id: &str,
    conv_id: &str,
    args: &Value,
) -> CoreResult<Value> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("get");
    match action {
        "get" => {
            let profile = resolve_effective_user_profile(paths, conv_id);
            Ok(json!({ "profile": profile }))
        }
        "set" => {
            let user_name = args
                .get("user_name")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| CoreError::Validation("missing required 'user_name'".into()))?;
            let preferred_address = args.get("preferred_address").and_then(Value::as_str);
            let session_prof = write_user_profile(
                &paths.conversation_user_profile_path(conv_id),
                user_name,
                preferred_address,
            )?;
            let _ = write_user_profile(
                &paths.global_user_profile_path(),
                user_name,
                preferred_address,
            );
            if let (Ok(ws), Ok(conv)) = (db.get_workspace(workspace_id), db.get_conversation(conv_id)) {
                let user_line = match &session_prof.preferred_address {
                    Some(addr) => format!("{} (address as \"{addr}\")", session_prof.user_name),
                    None => session_prof.user_name.clone(),
                };
                let _ = update_session_story_sections(
                    paths,
                    conv_id,
                    &ws.name,
                    &conv.created_at,
                    Some(&user_line),
                    None,
                    None,
                    None,
                );
                let _ = upsert_history_entry(
                    paths,
                    &HistoryEntry {
                        id: conv.id.clone(),
                        user_name: Some(session_prof.user_name.clone()),
                        workspace: ws.root_path,
                        workspace_id: ws.id,
                        title: conv.title,
                        started_at: conv.created_at,
                        last_active_at: conv.updated_at,
                        story_path: paths.conversation_story_path(conv_id).display().to_string(),
                    },
                );
            }
            Ok(json!({ "profile": session_prof }))
        }
        other => Err(CoreError::Validation(format!(
            "invalid brain_user_profile action '{other}' (expected 'get' or 'set')"
        ))),
    }
}

pub fn exec_brain_read_story(
    db: &BrainDb,
    paths: &BrainPaths,
    workspace_id: &str,
    active_conv_id: &str,
    args: &Value,
    allow_cross_workspace: bool,
) -> CoreResult<Value> {
    let target_conv_id = args
        .get("conversation_id")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(active_conv_id);
    verify_same_workspace(db, workspace_id, target_conv_id, allow_cross_workspace)?;

    let content = if target_conv_id == active_conv_id {
        let ws = db.get_workspace(workspace_id)?;
        let conv = db.get_conversation(active_conv_id)?;
        ensure_session_story_initialized(paths, active_conv_id, &ws.name, &conv.created_at)?
    } else {
        read_session_story(paths, target_conv_id)?
            .unwrap_or_else(|| "No story.md found for this session.".to_string())
    };
    Ok(json!({
        "conversation_id": target_conv_id,
        "story_path": paths.conversation_story_path(target_conv_id).display().to_string(),
        "content": content
    }))
}

pub fn exec_list_artifacts(
    db: &BrainDb,
    workspace_id: &str,
    active_conv_id: &str,
    args: &Value,
    allow_cross_workspace: bool,
) -> CoreResult<Value> {
    let scope = args
        .get("scope")
        .and_then(Value::as_str)
        .unwrap_or("current_session");
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .map(|n| (n as usize).clamp(1, 100))
        .unwrap_or(30);

    if let Some(conv_id) = args
        .get("conversation_id")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        verify_same_workspace(db, workspace_id, conv_id, allow_cross_workspace)?;
        let items = db.list_artifacts(conv_id)?;
        return Ok(json!({ "scope": "conversation", "artifacts": items }));
    }

    if scope == "workspace" {
        let items = db.list_workspace_artifacts(workspace_id, limit)?;
        Ok(json!({ "scope": "workspace", "artifacts": items }))
    } else {
        let items = db.list_artifacts(active_conv_id)?;
        Ok(json!({ "scope": "current_session", "artifacts": items }))
    }
}

pub fn exec_read_artifact(
    db: &BrainDb,
    paths: &BrainPaths,
    workspace_id: &str,
    active_conv_id: &str,
    args: &Value,
    allow_cross_workspace: bool,
) -> CoreResult<Value> {
    let filename = args
        .get("filename")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| CoreError::Validation("missing required 'filename'".into()))?;
    validate_artifact_filename(filename)?;

    let target_conv_id = args
        .get("conversation_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(active_conv_id);
    verify_same_workspace(db, workspace_id, target_conv_id, allow_cross_workspace)?;

    let record = db.get_artifact_by_filename(target_conv_id, filename)?;
    let artifacts_dir = fs::canonicalize(paths.conversation_artifacts_dir(target_conv_id))?;
    let target = artifacts_dir.join(&record.filename);
    if target.parent() != Some(artifacts_dir.as_path()) {
        return Err(CoreError::BoundaryViolation(
            "artifact path escapes conversation artifacts dir".into(),
        ));
    }
    let raw = fs::read_to_string(&target)?;
    let start_line = args
        .get("start_line")
        .and_then(Value::as_u64)
        .map(|n| n.max(1) as usize)
        .unwrap_or(1);
    let end_line = args
        .get("end_line")
        .and_then(Value::as_u64)
        .map(|n| n as usize);

    let all_lines: Vec<&str> = raw.lines().collect();
    let total_lines = all_lines.len();
    let slice_end = end_line.unwrap_or(total_lines).min(total_lines);
    let slice_start = start_line.min(total_lines.max(1));
    let sliced = if slice_start <= slice_end && !all_lines.is_empty() {
        all_lines[slice_start - 1..slice_end].join("\n")
    } else {
        String::new()
    };

    Ok(json!({
        "artifact": record,
        "total_lines": total_lines,
        "start_line": slice_start,
        "end_line": slice_end,
        "content": sliced
    }))
}

pub fn exec_brain_read_transcript(
    db: &BrainDb,
    paths: &BrainPaths,
    workspace_id: &str,
    active_conv_id: &str,
    args: &Value,
    allow_cross_workspace: bool,
) -> CoreResult<Value> {
    let target_conv_id = args
        .get("conversation_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(active_conv_id);
    verify_same_workspace(db, workspace_id, target_conv_id, allow_cross_workspace)?;

    if let Some(step_idx) = args.get("step_index").and_then(Value::as_u64) {
        let entry = read_transcript_step(paths, target_conv_id, step_idx as usize)?;
        return Ok(json!({
            "conversation_id": target_conv_id,
            "entry": entry
        }));
    }

    let tail = args
        .get("tail")
        .and_then(Value::as_u64)
        .map(|n| (n as usize).clamp(1, 50))
        .unwrap_or(20);
    let full = args.get("full").and_then(Value::as_bool).unwrap_or(false);
    let entries = read_transcript_tail(paths, target_conv_id, tail, full)?;
    Ok(json!({
        "conversation_id": target_conv_id,
        "order": "reverse_chronological",
        "count": entries.len(),
        "entries": entries
    }))
}

pub fn exec_read_skill(
    paths: &BrainPaths,
    workspace_root: &Path,
    args: &Value,
) -> CoreResult<Value> {
    let name = args
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| CoreError::Validation("missing required 'name'".into()))?;
    let loaded = load_skill_by_name(paths, workspace_root, name)?;
    Ok(json!({
        "name": loaded.summary.name,
        "scope": loaded.summary.scope,
        "path": loaded.summary.path,
        "body": loaded.body
    }))
}

pub fn dispatch_reconstruction_tool(
    ctx: &crate::tools::ToolContext<'_>,
    tool_name: &str,
    args: &Value,
) -> Option<CoreResult<crate::tools::ToolExecResult>> {
    let allow_cross_workspace = ctx
        .paths
        .is_global_workspace_root(&ctx.boundary.workspace_root().to_string_lossy());
    let out_res = match tool_name {
        "brain_enter_reconstruction" => {
            return Some(
                exec_brain_enter_reconstruction(ctx.db, ctx.conversation_id, args).map(|out| {
                    crate::tools::ToolExecResult {
                        output: out,
                        gate_decision_label: "auto_allow".into(),
                        status: "succeeded".into(),
                        denied: false,
                        side_effect: Some(crate::tools::ToolSideEffect::SessionModeUpdated {
                            mode: SessionMode::ReconstructionLocked,
                        }),
                    }
                }),
            );
        }
        "brain_read_history" => exec_brain_read_history(ctx.paths, ctx.workspace_id, args),
        "brain_core_file" => crate::tools::core_file_tools::exec_brain_core_file(ctx.paths, args),
        "memory_search" => crate::tools::memory_tools::exec_memory_search(ctx.db, args),
        "memory_get" => crate::tools::memory_tools::exec_memory_get(ctx.db, args),
        "brain_user_profile" => {
            exec_brain_user_profile(ctx.db, ctx.paths, ctx.workspace_id, ctx.conversation_id, args)
        }
        "brain_read_story" => exec_brain_read_story(
            ctx.db, ctx.paths, ctx.workspace_id, ctx.conversation_id, args, allow_cross_workspace,
        ),
        "list_artifacts" => exec_list_artifacts(
            ctx.db, ctx.workspace_id, ctx.conversation_id, args, allow_cross_workspace,
        ),
        "read_artifact" => exec_read_artifact(
            ctx.db, ctx.paths, ctx.workspace_id, ctx.conversation_id, args, allow_cross_workspace,
        ),
        "brain_read_transcript" => exec_brain_read_transcript(
            ctx.db, ctx.paths, ctx.workspace_id, ctx.conversation_id, args, allow_cross_workspace,
        ),
        "read_skill" => exec_read_skill(ctx.paths, ctx.boundary.workspace_root(), args),
        _ => return None,
    };

    Some(out_res.map(|out| crate::tools::ToolExecResult {
        output: crate::tools::verdict::redact_json(out, ctx.redactor),
        gate_decision_label: "auto_allow".into(),
        status: "succeeded".into(),
        denied: false,
        side_effect: None,
    }))
}
