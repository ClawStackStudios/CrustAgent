use std::fs;
use std::path::Path;

use serde::Serialize;
use tauri::State;

use crustagent_core::brain::types::{
    AllowedDirRecord, ArtifactRecord, CompactionCheckpointRecord, ConversationRecord,
    MessageRecord, PermissionMode, PermissionRuleRecord, ToolRunRecord, WorkspaceRecord,
};
use crustagent_core::error::CoreError;
use crustagent_core::gate::PendingGateSnapshot;
use crustagent_core::loop_engine::ActiveTurnSnapshot;
use crustagent_core::security::boundary::{canonicalize_existing_dir, inspect_git_worktree};
use crustagent_core::tools::git_diff::{inspect_workspace_git_diff, WorkspaceGitDiff};

use crate::ipc::{map_err, AppState, IpcResult};

#[derive(Debug, Serialize)]
pub struct WorkspaceSummary {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub git_branch: Option<String>,
    pub git_common_dir: Option<String>,
    pub is_worktree: bool,
    pub is_global: bool,
    pub permission_mode_override: Option<PermissionMode>,
    pub effective_permission_mode: PermissionMode,
    pub allowed_dirs_count: usize,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceSettingsPayload {
    pub workspace_id: String,
    pub permission_mode_override: Option<PermissionMode>,
    pub hooks_trusted: bool,
    pub allowed_dirs: Vec<AllowedDirRecord>,
    pub prefix_rules: Vec<PermissionRuleRecord>,
}

#[derive(Debug, Serialize)]
pub struct ConversationSummary {
    pub record: ConversationRecord,
    pub has_active_turn: bool,
    pub pending_gate_count: usize,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceConversationsGroup {
    pub workspace_id: String,
    pub conversations: Vec<ConversationSummary>,
}

fn summarize_conversation(state: &AppState, record: ConversationRecord) -> ConversationSummary {
    let has_active_turn = state.loop_engine.has_active_turn(&record.id);
    let pending_gate_count = state.gate.list_pending_for_conversation(&record.id).len();
    ConversationSummary {
        record,
        has_active_turn,
        pending_gate_count,
    }
}

#[derive(Debug, Serialize)]
pub struct ConversationDetail {
    pub conversation: ConversationRecord,
    pub messages: Vec<MessageRecord>,
    pub tool_runs: Vec<ToolRunRecord>,
    pub latest_checkpoint: Option<CompactionCheckpointRecord>,
    pub artifacts: Vec<ArtifactRecord>,
    pub pending_gates: Vec<PendingGateSnapshot>,
    pub active_turn: Option<ActiveTurnSnapshot>,
    pub context_limit: u64,
}

fn enrich_workspace(state: &AppState, ws: WorkspaceRecord, global_mode: PermissionMode) -> WorkspaceSummary {
    let git = inspect_git_worktree(Path::new(&ws.root_path));
    let allowed_dirs_count = state
        .db
        .list_allowed_dirs(&ws.id)
        .map(|v| v.len())
        .unwrap_or(0);
    let is_global = state.paths.is_global_workspace_root(&ws.root_path);
    WorkspaceSummary {
        id: ws.id,
        name: ws.name,
        root_path: ws.root_path,
        git_branch: git.as_ref().and_then(|g| g.branch.clone()),
        git_common_dir: ws.git_common_dir,
        is_worktree: ws.is_worktree,
        is_global,
        permission_mode_override: ws.permission_mode,
        effective_permission_mode: ws.permission_mode.unwrap_or(global_mode),
        allowed_dirs_count,
    }
}

#[tauri::command]
pub fn list_workspaces(state: State<'_, AppState>) -> IpcResult<Vec<WorkspaceSummary>> {
    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    let rows = state
        .db
        .list_workspaces()
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(rows
        .into_iter()
        .map(|ws| enrich_workspace(&state, ws, settings.global_permission_mode))
        .collect())
}

/// Opens (or creates) the single active Global Session workspace & conversation (`~/.crustagent/global/`).
/// Archiving the active Global Session lets this command spin up a fresh Global thread.
#[tauri::command]
pub fn open_global_session(
    state: State<'_, AppState>,
    model_id: Option<String>,
) -> IpcResult<(WorkspaceSummary, ConversationSummary)> {
    state
        .paths
        .bootstrap()
        .map_err(|e| map_err(e, &state.redactor))?;
    let global_dir = state.paths.global_session_dir();
    let global_path = global_dir.display().to_string();
    let ws = state
        .db
        .add_or_get_workspace("Global Session", &global_path, None, false)
        .map_err(|e| map_err(e, &state.redactor))?;
    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    let active_convs = state
        .db
        .list_conversations(&ws.id, None)
        .map_err(|e| map_err(e, &state.redactor))?;
    let conv = match active_convs.into_iter().next() {
        Some(existing) => existing,
        None => state
            .db
            .create_conversation(&ws.id, "Global Session", model_id.as_deref())
            .map_err(|e| map_err(e, &state.redactor))?,
    };
    Ok((
        enrich_workspace(&state, ws, settings.global_permission_mode),
        summarize_conversation(&state, conv),
    ))
}

#[tauri::command]
pub fn add_workspace(state: State<'_, AppState>, root_path: String) -> IpcResult<WorkspaceSummary> {
    let canonical = canonicalize_existing_dir(Path::new(&root_path))
        .map_err(|e| map_err(e, &state.redactor))?;
    if canonical == Path::new("/") {
        return Err(map_err(
            CoreError::Validation("cannot open filesystem root '/' as a workspace".into()),
            &state.redactor,
        ));
    }
    let name = canonical
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| canonical.display().to_string());
    let git = inspect_git_worktree(&canonical);
    let git_common = git
        .as_ref()
        .map(|g| g.git_common_dir.display().to_string());
    let is_wt = git.as_ref().map(|g| g.is_worktree).unwrap_or(false);

    let ws = state
        .db
        .add_or_get_workspace(
            &name,
            &canonical.display().to_string(),
            git_common.as_deref(),
            is_wt,
        )
        .map_err(|e| map_err(e, &state.redactor))?;
    let _ = crustagent_core::brain::ensure_workspace_crustagent_dir(&canonical);
    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(enrich_workspace(&state, ws, settings.global_permission_mode))
}

#[tauri::command]
pub fn remove_workspace(state: State<'_, AppState>, workspace_id: String) -> IpcResult<()> {
    let convs = state
        .db
        .list_conversations(&workspace_id, None)
        .map_err(|e| map_err(e, &state.redactor))?;
    for c in &convs {
        state.loop_engine.cancel_turn(&c.id);
    }
    let conv_ids = state
        .db
        .delete_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let _ = fs::remove_dir_all(state.paths.project_dir(&workspace_id));
    for cid in conv_ids {
        let _ = fs::remove_dir_all(state.paths.conversation_dir(&cid));
    }
    Ok(())
}

#[tauri::command]
pub fn get_workspace_settings(
    state: State<'_, AppState>,
    workspace_id: String,
) -> IpcResult<WorkspaceSettingsPayload> {
    let ws = state
        .db
        .get_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let allowed_dirs = state
        .db
        .list_allowed_dirs(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let prefix_rules = state
        .db
        .list_permission_rules(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(WorkspaceSettingsPayload {
        workspace_id,
        permission_mode_override: ws.permission_mode,
        hooks_trusted: ws.hooks_trusted,
        allowed_dirs,
        prefix_rules,
    })
}

#[tauri::command]
pub fn set_workspace_hooks_trusted(
    state: State<'_, AppState>,
    workspace_id: String,
    trusted: bool,
) -> IpcResult<()> {
    state
        .db
        .set_workspace_hooks_trusted(&workspace_id, trusted)
        .map(|_| ())
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn update_workspace_permission_mode(
    state: State<'_, AppState>,
    workspace_id: String,
    mode: Option<PermissionMode>,
) -> IpcResult<WorkspaceSummary> {
    let ws = state
        .db
        .update_workspace_permission_mode(&workspace_id, mode)
        .map_err(|e| map_err(e, &state.redactor))?;
    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(enrich_workspace(&state, ws, settings.global_permission_mode))
}

#[tauri::command]
pub fn add_allowed_external_dir(
    state: State<'_, AppState>,
    workspace_id: String,
    path: String,
) -> IpcResult<AllowedDirRecord> {
    let canonical = canonicalize_existing_dir(Path::new(&path))
        .map_err(|e| map_err(e, &state.redactor))?;
    if canonical == Path::new("/") {
        return Err(map_err(
            CoreError::Validation("refusing to allow '/' as an external directory".into()),
            &state.redactor,
        ));
    }
    state
        .db
        .add_allowed_dir(&workspace_id, &canonical.display().to_string())
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn remove_allowed_external_dir(state: State<'_, AppState>, dir_id: String) -> IpcResult<()> {
    state
        .db
        .remove_allowed_dir(&dir_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn delete_permission_rule(state: State<'_, AppState>, rule_id: String) -> IpcResult<()> {
    state
        .db
        .delete_permission_rule(&rule_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn list_conversations(
    state: State<'_, AppState>,
    workspace_id: String,
    query: Option<String>,
) -> IpcResult<Vec<ConversationSummary>> {
    let rows = state
        .db
        .list_conversations(&workspace_id, query.as_deref())
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(rows
        .into_iter()
        .map(|record| summarize_conversation(&state, record))
        .collect())
}

#[tauri::command]
pub fn list_all_workspace_conversations(
    state: State<'_, AppState>,
    query: Option<String>,
) -> IpcResult<Vec<WorkspaceConversationsGroup>> {
    let groups = state
        .db
        .list_all_workspace_conversations(query.as_deref())
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(groups
        .into_iter()
        .map(|g| WorkspaceConversationsGroup {
            workspace_id: g.workspace_id,
            conversations: g
                .conversations
                .into_iter()
                .map(|r| summarize_conversation(&state, r))
                .collect(),
        })
        .collect())
}

#[tauri::command]
pub fn list_archived_workspace_conversations(
    state: State<'_, AppState>,
    query: Option<String>,
) -> IpcResult<Vec<WorkspaceConversationsGroup>> {
    let groups = state
        .db
        .list_archived_workspace_conversations(query.as_deref())
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(groups
        .into_iter()
        .map(|g| WorkspaceConversationsGroup {
            workspace_id: g.workspace_id,
            conversations: g
                .conversations
                .into_iter()
                .map(|r| summarize_conversation(&state, r))
                .collect(),
        })
        .collect())
}

#[tauri::command]
pub fn create_conversation(
    state: State<'_, AppState>,
    workspace_id: String,
    model_id: Option<String>,
) -> IpcResult<ConversationSummary> {
    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    let chosen_model = model_id.or(settings.default_model_id);
    let record = state
        .db
        .create_conversation(&workspace_id, "New Chat", chosen_model.as_deref())
        .map_err(|e| map_err(e, &state.redactor))?;
    if let Ok(ws) = state.db.get_workspace(&workspace_id) {
        let _ = crustagent_core::brain::session_story::ensure_session_story_initialized(
            &state.paths,
            &record.id,
            &ws.name,
            &record.created_at,
        );
        let user_name = crustagent_core::brain::history::resolve_effective_user_profile(
            &state.paths,
            &record.id,
        )
        .map(|p| p.user_name);
        let _ = crustagent_core::brain::history::upsert_history_entry(
            &state.paths,
            &crustagent_core::brain::history::HistoryEntry {
                id: record.id.clone(),
                user_name,
                workspace: ws.root_path,
                workspace_id: ws.id,
                title: record.title.clone(),
                started_at: record.created_at.clone(),
                last_active_at: record.updated_at.clone(),
                story_path: state
                    .paths
                    .conversation_story_path(&record.id)
                    .display()
                    .to_string(),
            },
        );
    }
    Ok(ConversationSummary {
        record,
        has_active_turn: false,
        pending_gate_count: 0,
    })
}

#[tauri::command]
pub fn rename_conversation(
    state: State<'_, AppState>,
    conversation_id: String,
    title: String,
) -> IpcResult<ConversationRecord> {
    state
        .db
        .rename_conversation(&conversation_id, title.trim())
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn fork_conversation(
    state: State<'_, AppState>,
    conversation_id: String,
    up_to_message_id: String,
) -> IpcResult<ConversationSummary> {
    let record = state
        .db
        .fork_conversation(&conversation_id, &up_to_message_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    if let Ok(ws) = state.db.get_workspace(&record.workspace_id) {
        let _ = crustagent_core::brain::session_story::ensure_session_story_initialized(
            &state.paths,
            &record.id,
            &ws.name,
            &record.created_at,
        );
        let user_name = crustagent_core::brain::history::resolve_effective_user_profile(
            &state.paths,
            &record.id,
        )
        .map(|p| p.user_name);
        let _ = crustagent_core::brain::history::upsert_history_entry(
            &state.paths,
            &crustagent_core::brain::history::HistoryEntry {
                id: record.id.clone(),
                user_name,
                workspace: ws.root_path,
                workspace_id: ws.id,
                title: record.title.clone(),
                started_at: record.created_at.clone(),
                last_active_at: record.updated_at.clone(),
                story_path: state
                    .paths
                    .conversation_story_path(&record.id)
                    .display()
                    .to_string(),
            },
        );
    }
    Ok(ConversationSummary {
        record,
        has_active_turn: false,
        pending_gate_count: 0,
    })
}

#[tauri::command]
pub fn archive_conversation(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<String> {
    state.loop_engine.cancel_turn(&conversation_id);
    state
        .db
        .archive_conversation(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(conversation_id)
}

#[tauri::command]
pub fn recall_archived_conversation(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<ConversationSummary> {
    let record = state
        .db
        .recall_archived_conversation(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(summarize_conversation(&state, record))
}

#[tauri::command]
pub fn delete_conversation(state: State<'_, AppState>, conversation_id: String) -> IpcResult<()> {
    state.loop_engine.cancel_turn(&conversation_id);
    state
        .db
        .delete_conversation(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let _ = fs::remove_dir_all(state.paths.conversation_dir(&conversation_id));
    let _ = crustagent_core::brain::history::remove_history_entry(&state.paths, &conversation_id);
    Ok(())
}

#[tauri::command]
pub fn get_conversation_detail(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<ConversationDetail> {
    let conversation = state
        .db
        .get_conversation(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let messages = state
        .db
        .list_messages(&conversation_id, None)
        .map_err(|e| map_err(e, &state.redactor))?;
    let tool_runs = state
        .db
        .list_tool_runs(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let latest_checkpoint = state
        .db
        .latest_compaction_checkpoint(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let artifacts = state
        .db
        .list_artifacts(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let pending_gates = state.gate.list_pending_for_conversation(&conversation_id);
    let active_turn = state.loop_engine.active_turn_snapshot(&conversation_id);
    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    let model = conversation
        .model_id
        .as_deref()
        .or(settings.default_model_id.as_deref())
        .unwrap_or("");
    let (context_limit, _) = state.lookup_model(model);

    Ok(ConversationDetail {
        conversation,
        messages,
        tool_runs,
        latest_checkpoint,
        artifacts,
        pending_gates,
        active_turn,
        context_limit,
    })
}

#[tauri::command]
pub fn get_workspace_git_diff(
    state: State<'_, AppState>,
    workspace_id: String,
) -> IpcResult<WorkspaceGitDiff> {
    let ws = state
        .db
        .get_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    inspect_workspace_git_diff(Path::new(&ws.root_path), &state.redactor)
        .map_err(|e| map_err(e, &state.redactor))
}
