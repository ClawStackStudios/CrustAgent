use serde::Serialize;
use tauri::State;

use crustagent_core::brain::types::{CompactionCheckpointRecord, ConversationRecord};
use crustagent_core::error::CoreError;
use crustagent_core::gate::GateDecision;

use crate::ipc::{map_err, AppState, IpcResult};

#[derive(Debug, Serialize)]
pub struct StartTurnAck {
    pub conversation_id: String,
    pub started: bool,
}

#[tauri::command]
pub async fn send_message(
    state: State<'_, AppState>,
    conversation_id: String,
    content: String,
    model_id: Option<String>,
) -> IpcResult<StartTurnAck> {
    if state.loop_engine.has_active_turn(&conversation_id) {
        return Err(map_err(
            CoreError::TurnAlreadyActive(conversation_id),
            &state.redactor,
        ));
    }

    let conv = state
        .db
        .get_conversation(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;

    let chosen_model = model_id
        .filter(|s| !s.trim().is_empty())
        .or(conv.model_id)
        .or(settings.default_model_id)
        .ok_or_else(|| {
            map_err(
                CoreError::Validation("Please select an OpenRouter model in Settings first".into()),
                &state.redactor,
            )
        })?;

    let _ = state
        .db
        .update_conversation_model(&conversation_id, &chosen_model);
    let (context_limit, supports_tools) = state.lookup_model(&chosen_model);
    let engine = state.loop_engine.clone();
    let conv_c = conversation_id.clone();

    tauri::async_runtime::spawn(async move {
        let _ = engine
            .run_user_turn(&conv_c, &content, &chosen_model, context_limit, supports_tools)
            .await;
    });

    Ok(StartTurnAck {
        conversation_id,
        started: true,
    })
}

#[tauri::command]
pub fn cancel_turn(state: State<'_, AppState>, conversation_id: String) -> bool {
    state.loop_engine.cancel_turn(&conversation_id)
}

#[tauri::command]
pub fn resolve_gate(
    state: State<'_, AppState>,
    gate_id: String,
    decision: GateDecision,
) -> IpcResult<Option<String>> {
    state
        .gate
        .resolve(&gate_id, decision)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub async fn compact_conversation(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<CompactionCheckpointRecord> {
    let conv = state
        .db
        .get_conversation(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    let model = conv
        .model_id
        .or(settings.default_model_id)
        .ok_or_else(|| {
            map_err(
                CoreError::Validation("No model configured for compaction".into()),
                &state.redactor,
            )
        })?;
    let (context_limit, supports_tools) = state.lookup_model(&model);
    state
        .loop_engine
        .compact_now(&conversation_id, &model, context_limit, supports_tools)
        .await
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn update_conversation_model(
    state: State<'_, AppState>,
    conversation_id: String,
    model_id: String,
) -> IpcResult<ConversationRecord> {
    state
        .db
        .update_conversation_model(&conversation_id, &model_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn release_reconstruction_mode(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<ConversationRecord> {
    state
        .loop_engine
        .release_reconstruction_mode(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn cancel_goal(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<ConversationRecord> {
    state
        .loop_engine
        .cancel_goal(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn resume_goal(
    state: State<'_, AppState>,
    conversation_id: String,
    extra_continuations: Option<u32>,
) -> IpcResult<ConversationRecord> {
    state
        .loop_engine
        .resume_goal(&conversation_id, extra_continuations)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn exit_plan_mode(
    state: State<'_, AppState>,
    conversation_id: String,
) -> IpcResult<ConversationRecord> {
    state
        .loop_engine
        .exit_plan_mode(&conversation_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn kill_terminal_command(
    state: State<'_, AppState>,
    command_id: String,
) -> IpcResult<bool> {
    state
        .terminals
        .kill(&command_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub async fn run_user_terminal_command(
    state: State<'_, AppState>,
    workspace_id: String,
    command: String,
) -> IpcResult<serde_json::Value> {
    let ws = state
        .db
        .get_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let cwd = std::path::Path::new(&ws.root_path)
        .canonicalize()
        .map_err(|e| map_err(crustagent_core::error::CoreError::Io(e.to_string()), &state.redactor))?;
    crustagent_core::tools::terminal::exec_run_command(
        &command,
        &cwd,
        None,
        state.shutdown_token.child_token(),
        &state.terminals,
        &state.redactor,
        |_| {},
    )
    .await
    .map_err(|e| map_err(e, &state.redactor))
}

