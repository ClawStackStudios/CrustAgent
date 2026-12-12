use serde::Serialize;
use std::path::Path;
use tauri::State;

use crustagent_core::brain::customizations::{
    discover_skills, load_customizations, LoadedRule, SkillSummary,
};
use crustagent_core::brain::plugins::{discover_plugins, set_plugin_enabled, DiscoveredPlugin};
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
use crustagent_core::tools::artifacts::read_artifact_content;

use crate::ipc::{map_err, AppState, IpcResult};

#[derive(Debug, Serialize)]
pub struct ArtifactContentPayload {
    pub record: ArtifactRecord,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct CustomizationsOverview {

    pub rules: Vec<LoadedRule>,
    pub workflows: Vec<WorkflowSummary>,
    pub skills: Vec<SkillSummary>,
    pub plugins: Vec<DiscoveredPlugin>,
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
    workspace_id: String,
) -> IpcResult<CustomizationsOverview> {
    let ws = state
        .db
        .get_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let ws_root = Path::new(&ws.root_path);
    let bundle = load_customizations(&state.paths, ws_root);
    let workflows = discover_workflows(&state.paths, ws_root);
    let plugins = discover_plugins(&state.paths, ws_root);
    Ok(CustomizationsOverview {
        rules: bundle.rules,
        workflows,
        skills: bundle.skills,
        plugins,
    })
}

#[tauri::command]
pub fn toggle_plugin(
    state: State<'_, AppState>,
    workspace_id: String,
    plugin_name: String,
    enabled: bool,
) -> IpcResult<CustomizationsOverview> {
    set_plugin_enabled(&state.paths, &plugin_name, enabled)
        .map_err(|e| map_err(e, &state.redactor))?;
    list_customizations_overview(state, workspace_id)
}

#[tauri::command]
pub fn list_slash_commands(
    state: State<'_, AppState>,
    workspace_id: String,
) -> IpcResult<Vec<SlashCommandEntry>> {
    let ws = state
        .db
        .get_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(core_list_slash_commands(&state.paths, Path::new(&ws.root_path)))
}
