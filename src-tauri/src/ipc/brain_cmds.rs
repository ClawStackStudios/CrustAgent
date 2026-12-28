use serde::Serialize;
use std::path::Path;
use tauri::State;

use crustagent_core::brain::customizations::{
    discover_skills, load_customizations, LoadedRule, SkillSummary,
};
use crustagent_core::brain::plugins::{
    discover_plugins, set_plugin_enabled, set_plugin_hooks_allowed, DiscoveredPlugin,
};
use crustagent_core::brain::workflows::{discover_workflows, WorkflowSummary};
use crustagent_core::loop_engine::session_lock::{
    list_slash_commands as core_list_slash_commands, SlashCommandEntry,
};
use crustagent_core::brain::session_story::read_session_story;
use crustagent_core::brain::story::BrainTarget;
use crustagent_core::brain::types::{
    ArtifactRecord, BrainEntryRecord, BrainTier, WorkspaceArtifactSummary,
};
use crustagent_core::events::{EventSink, HarnessEvent};
use crustagent_core::hooks::types::{HookLayer, HookSpec};
use crustagent_core::hooks::user_loader::{load_all_runtime_hooks, set_user_hook_enabled};
use crustagent_core::tools::artifacts::read_artifact_content;

use crate::ipc::{map_err, AppState, IpcResult};

#[derive(Debug, Serialize)]
pub struct ArtifactContentPayload {
    pub record: ArtifactRecord,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct HookOverviewItem {
    pub name: String,
    pub scope: String,
    pub event: String,
    pub hook_type: String,
    pub matcher: Option<String>,
    pub decision: Option<String>,
    pub path: Option<String>,
    pub enabled: bool,
    pub can_toggle: bool,
}

#[derive(Debug, Serialize)]
pub struct CustomizationsOverview {
    pub rules: Vec<LoadedRule>,
    pub rules_total_tokens: usize,
    pub rules_token_cap: usize,
    pub rules_file_byte_cap: usize,
    pub workflows: Vec<WorkflowSummary>,
    pub skills: Vec<SkillSummary>,
    pub plugins: Vec<DiscoveredPlugin>,
    pub hooks: Vec<HookOverviewItem>,
    pub hooks_trusted: bool,
}

#[derive(Debug, Serialize)]
pub struct BrainSnapshot {
    pub workspace_id: String,
    pub story_markdown: String,
    pub promoted_markdown: String,
    pub story_entries: Vec<BrainEntryRecord>,
    pub promoted_entries: Vec<BrainEntryRecord>,
}

#[tauri::command]
pub fn list_artifacts(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<Vec<ArtifactRecord>> {
    state
        .db
        .list_artifacts(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn list_workspace_artifacts(
    state: State<'_, AppState>,
    workspace_id: String,
    limit: Option<usize>,
) -> IpcResult<Vec<WorkspaceArtifactSummary>> {
    state
        .db
        .list_workspace_artifacts(&workspace_id, limit.unwrap_or(50))
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn list_workspace_skills(
    state: State<'_, AppState>,
    workspace_id: String,
) -> IpcResult<Vec<SkillSummary>> {
    let ws = state
        .db
        .get_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(discover_skills(&state.paths, Path::new(&ws.root_path)))
}

#[tauri::command]
pub fn get_session_story(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<Option<String>> {
    read_session_story(&state.paths, &conversation_id).map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn read_artifact(
    state: State<'_, AppState>,
    conversation_id: String,
    artifact_id: String,
) -> IpcResult<ArtifactContentPayload> {
    let (record, content) =
        read_artifact_content(&state.db, &state.paths, &conversation_id, &artifact_id)
            .map_err(|e| map_err(e, &state.redactor))?;
    Ok(ArtifactContentPayload { record, content })
}

#[tauri::command]
pub async fn get_brain_state(
    state: State<'_, AppState>,
    workspace_id: String,
) -> IpcResult<BrainSnapshot> {
    let story_markdown = state
        .brain
        .read_markdown(&BrainTarget::ProjectStory(workspace_id.clone()))
        .await
        .map_err(|e| map_err(e, &state.redactor))?;
    let promoted_markdown = state
        .brain
        .read_markdown(&BrainTarget::GlobalPromoted)
        .await
        .map_err(|e| map_err(e, &state.redactor))?;
    let story_entries = state
        .db
        .list_brain_entries(BrainTier::Story, Some(&workspace_id))
        .map_err(|e| map_err(e, &state.redactor))?;
    let promoted_entries = state
        .db
        .list_brain_entries(BrainTier::Promoted, None)
        .map_err(|e| map_err(e, &state.redactor))?;

    Ok(BrainSnapshot {
        workspace_id,
        story_markdown,
        promoted_markdown,
        story_entries,
        promoted_entries,
    })
}

#[tauri::command]
pub async fn promote_brain_entry(
    state: State<'_, AppState>,
    workspace_id: String,
    source_entry_id: Option<String>,
    summary: String,
    content: String,
) -> IpcResult<BrainSnapshot> {
    let ws = state
        .db
        .get_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    state
        .brain
        .promote_entry(
            Some(&ws.name),
            source_entry_id.as_deref(),
            None,
            &summary,
            &content,
        )
        .await
        .map_err(|e| map_err(e, &state.redactor))?;
    state.event_sink.emit(HarnessEvent::BrainUpdated {
        workspace_id: workspace_id.clone(),
        scope: "promoted".into(),
    });
    get_brain_state(state, workspace_id).await
}

#[tauri::command]
pub async fn forget_brain_entry(
    state: State<'_, AppState>,
    tier: BrainTier,
    workspace_id: String,
    entry_id: String,
) -> IpcResult<BrainSnapshot> {
    let ws_opt = match tier {
        BrainTier::Story => Some(workspace_id.as_str()),
        BrainTier::Promoted => None,
    };
    state
        .brain
        .forget_entry(tier, ws_opt, &entry_id)
        .await
        .map_err(|e| map_err(e, &state.redactor))?;
    state.event_sink.emit(HarnessEvent::BrainUpdated {
        workspace_id: workspace_id.clone(),
        scope: tier.as_str().to_string(),
    });
    get_brain_state(state, workspace_id).await
}

#[tauri::command]
pub fn list_customizations_overview(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
) -> IpcResult<CustomizationsOverview> {
    let ws = match workspace_id.as_deref().filter(|s| !s.is_empty()) {
        Some(id) => Some(
            state
                .db
                .get_workspace(id)
                .map_err(|e| map_err(e, &state.redactor))?,
        ),
        None => None,
    };
    let ws_root = ws
        .as_ref()
        .map(|w| Path::new(&w.root_path).to_path_buf())
        .unwrap_or_else(|| state.paths.crustagent_home());
    let bundle = load_customizations(&state.paths, &ws_root);
    let workflows = discover_workflows(&state.paths, &ws_root);
    let plugins = discover_plugins(&state.paths, &ws_root);
    let rules_total_tokens: usize = bundle
        .rules
        .iter()
        .filter(|r| !r.demoted_to_pointer)
        .map(|r| (r.content.len() + 3) / 4)
        .sum();
    let mut hooks: Vec<HookOverviewItem> = vec![
        HookOverviewItem {
            name: "PlanMode Read-Only Lock".into(),
            scope: "system".into(),
            event: "PreToolUse".into(),
            hook_type: "system".into(),
            matcher: Some("write_to_file|replace_file_content|multi_replace_file_content|run_command".into()),
            decision: Some("deny".into()),
            path: None,
            enabled: true,
            can_toggle: false,
        },
        HookOverviewItem {
            name: "Reconstruction Lock".into(),
            scope: "system".into(),
            event: "PreToolUse".into(),
            hook_type: "system".into(),
            matcher: Some("mutating_tools".into()),
            decision: Some("deny".into()),
            path: None,
            enabled: true,
            can_toggle: false,
        },
        HookOverviewItem {
            name: "Vault & Secret Guard".into(),
            scope: "system".into(),
            event: "PreToolUse".into(),
            hook_type: "system".into(),
            matcher: Some("vault_files".into()),
            decision: Some("deny".into()),
            path: None,
            enabled: true,
            can_toggle: false,
        },
    ];
    for h in load_all_runtime_hooks(&state.paths, &ws_root) {
        let is_plugin = h
            .source_path
            .components()
            .any(|c| c.as_os_str() == "plugins");
        let scope = if is_plugin {
            "plugin".to_string()
        } else {
            match h.layer {
                HookLayer::Global => "global",
                HookLayer::Workspace => "workspace",
                HookLayer::System => "system",
            }
            .to_string()
        };
        let (hook_type, decision) = match &h.spec {
            HookSpec::Rule(r) => (
                "rule".to_string(),
                Some(format!("{:?}", r.action).to_lowercase()),
            ),
            HookSpec::Command(_) => ("command".to_string(), None),
        };
        hooks.push(HookOverviewItem {
            name: h.spec.name().to_string(),
            scope,
            event: h.spec.event().as_str().to_string(),
            hook_type,
            matcher: h.spec.matcher().map(str::to_string),
            decision,
            path: Some(h.source_path.display().to_string()),
            enabled: h.spec.enabled(),
            can_toggle: h.layer != HookLayer::System,
        });
    }
    Ok(CustomizationsOverview {
        rules: bundle.rules,
        rules_total_tokens,
        rules_token_cap: 16_000,
        rules_file_byte_cap: 24_000,
        workflows,
        skills: bundle.skills,
        plugins,
        hooks,
        hooks_trusted: ws.as_ref().map(|w| w.hooks_trusted).unwrap_or(false),
    })
}

#[tauri::command]
pub fn toggle_plugin(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
    plugin_name: String,
    enabled: bool,
) -> IpcResult<CustomizationsOverview> {
    set_plugin_enabled(&state.paths, &plugin_name, enabled)
        .map_err(|e| map_err(e, &state.redactor))?;
    list_customizations_overview(state, workspace_id)
}

#[tauri::command]
pub fn toggle_plugin_hooks(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
    plugin_name: String,
    allow_hooks: bool,
) -> IpcResult<CustomizationsOverview> {
    set_plugin_hooks_allowed(&state.paths, &plugin_name, allow_hooks)
        .map_err(|e| map_err(e, &state.redactor))?;
    list_customizations_overview(state, workspace_id)
}

#[tauri::command]
pub fn toggle_user_hook(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
    source_path: String,
    hook_name: String,
    enabled: bool,
) -> IpcResult<CustomizationsOverview> {
    let ws_root = match workspace_id.as_deref().filter(|s| !s.is_empty()) {
        Some(id) => {
            let ws = state
                .db
                .get_workspace(id)
                .map_err(|e| map_err(e, &state.redactor))?;
            Path::new(&ws.root_path).to_path_buf()
        }
        None => state.paths.crustagent_home(),
    };
    set_user_hook_enabled(
        &state.paths,
        &ws_root,
        Path::new(&source_path),
        &hook_name,
        enabled,
    )
    .map_err(|e| map_err(e, &state.redactor))?;
    list_customizations_overview(state, workspace_id)
}

#[tauri::command]
pub fn list_slash_commands(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
) -> IpcResult<Vec<SlashCommandEntry>> {
    let ws_root = match workspace_id.as_deref().filter(|s| !s.is_empty()) {
        Some(id) => {
            let ws = state
                .db
                .get_workspace(id)
                .map_err(|e| map_err(e, &state.redactor))?;
            Path::new(&ws.root_path).to_path_buf()
        }
        None => state.paths.crustagent_home(),
    };
    Ok(core_list_slash_commands(&state.paths, &ws_root))
}

#[tauri::command]
pub fn list_agent_edits(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<Vec<crustagent_core::tools::git_diff::GitDiffFile>> {
    crustagent_core::tools::agent_edits::list_agent_edits(&state.paths, &conversation_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[derive(Debug, Serialize)]
pub struct GlobalCoreFileStatus {
    pub filename: String,
    pub path: String,
    pub exists: bool,
    pub content: String,
    pub char_count: usize,
    pub max_chars: usize,
    pub near_limit: bool,
    pub truncated: bool,
}

fn core_file_status(
    paths: &crustagent_core::brain::BrainPaths,
    kind: crustagent_core::brain::bootstrap_budget::CoreFileKind,
) -> GlobalCoreFileStatus {
    let path = paths.global_core_file_path(kind);
    let max_chars = kind.max_chars();
    let is_sym = std::fs::symlink_metadata(&path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false);
    if !path.is_file() || is_sym {
        return GlobalCoreFileStatus {
            filename: kind.filename().into(),
            path: path.display().to_string(),
            exists: false,
            content: String::new(),
            char_count: 0,
            max_chars,
            near_limit: false,
            truncated: false,
        };
    }
    let content = std::fs::read_to_string(&path).unwrap_or_default();
    let char_count = content.trim().chars().count();
    let near_limit =
        (char_count as f64) >= (max_chars as f64) * crustagent_core::brain::bootstrap_budget::NEAR_LIMIT_RATIO;
    let truncated = char_count > max_chars;
    GlobalCoreFileStatus {
        filename: kind.filename().into(),
        path: path.display().to_string(),
        exists: true,
        content,
        char_count,
        max_chars,
        near_limit,
        truncated,
    }
}

#[tauri::command]
pub fn read_global_core_files(state: State<'_, AppState>) -> IpcResult<Vec<GlobalCoreFileStatus>> {
    Ok(crustagent_core::brain::bootstrap_budget::CoreFileKind::ALL
        .into_iter()
        .map(|kind| core_file_status(&state.paths, kind))
        .collect())
}

#[tauri::command]
pub fn save_global_core_file(
    state: State<'_, AppState>,
    filename: String,
    content: String,
) -> IpcResult<Vec<GlobalCoreFileStatus>> {
    let args = serde_json::json!({
        "action": "write",
        "file": filename,
        "content": content,
    });
    crustagent_core::tools::core_file_tools::exec_brain_core_file(&state.paths, &args)
        .map_err(|e| map_err(e, &state.redactor))?;
    read_global_core_files(state)
}

#[tauri::command]
pub fn delete_global_core_file(
    state: State<'_, AppState>,
    filename: String,
) -> IpcResult<Vec<GlobalCoreFileStatus>> {
    let kind = crustagent_core::brain::bootstrap_budget::CoreFileKind::from_filename(&filename)
        .ok_or_else(|| {
            map_err(
                crustagent_core::error::CoreError::Validation(format!(
                    "unsupported core file '{filename}'"
                )),
                &state.redactor,
            )
        })?;
    let path = state.paths.global_core_file_path(kind);
    if let Ok(meta) = std::fs::symlink_metadata(&path) {
        if meta.file_type().is_symlink() {
            return Err(map_err(
                crustagent_core::error::CoreError::BoundaryViolation(
                    "refusing to delete symlinked global core file".into(),
                ),
                &state.redactor,
            ));
        }
        let _ = std::fs::remove_file(&path);
    }
    read_global_core_files(state)
}

