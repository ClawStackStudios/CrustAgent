use serde::Serialize;
use tauri::State;

use crustagent_core::brain::types::{CompactionCheckpointRecord, ConversationRecord, ReasoningEffort};
use crustagent_core::error::CoreError;
use crustagent_core::events::EventSink;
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
pub fn set_conversation_reasoning_effort(
    state: State<'_, AppState>,
    conversation_id: String,
    effort: ReasoningEffort,
) -> IpcResult<ConversationRecord> {
    state
        .db
        .set_conversation_reasoning_effort(&conversation_id, effort)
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
    conversation_id: Option<String>,
    task_id: Option<String>,
    command: String,
) -> IpcResult<serde_json::Value> {
    let ws = state
        .db
        .get_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let cwd = std::path::Path::new(&ws.root_path)
        .canonicalize()
        .map_err(|e| map_err(crustagent_core::error::CoreError::Io(e.to_string()), &state.redactor))?;

    let tid = task_id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("user-{nanos}")
        });
    let cancel = state.shutdown_token.child_token();
    let preview: String = state.redactor.redact(&command).chars().take(240).collect();
    let snap = state
        .terminals
        .tasks()
        .register_task(
            tid.clone(),
            crustagent_core::tools::task_registry::TaskOwner::User,
            &workspace_id,
            conversation_id.as_deref(),
            preview,
            false,
            cancel.clone(),
        )
        .map_err(|e| map_err(e, &state.redactor))?;
    state.event_sink.emit(crustagent_core::events::HarnessEvent::TerminalTaskUpdated { task: snap });

    let reg = state.terminals.clone();
    let sink = state.event_sink.clone();
    let tid_c = tid.clone();
    let started = std::time::Instant::now();
    let out = crustagent_core::tools::terminal::exec_run_command_with_id(
        tid.clone(),
        &command,
        &cwd,
        None,
        cancel,
        &state.terminals,
        &state.redactor,
        move |chunk| {
            reg.tasks().append_output(&tid_c, chunk);
            sink.emit(crustagent_core::events::HarnessEvent::TerminalTaskChunk {
                task_id: tid_c.clone(),
                chunk: chunk.to_string(),
            });
        },
    )
    .await
    .map_err(|e| map_err(e, &state.redactor))?;

    let (status, exit_code) = crustagent_core::tools::task_runner::classify_outcome(&out);
    if let Some(done) = state.terminals.tasks().finish_task(&tid, status, exit_code) {
        state.event_sink.emit(crustagent_core::events::HarnessEvent::TerminalTaskUpdated { task: done });
    }
    let mut enriched = out;
    enriched["duration_ms"] = serde_json::json!(started.elapsed().as_millis() as i64);
    enriched["task_id"] = serde_json::json!(tid);
    Ok(enriched)
}

#[tauri::command]
pub fn list_terminal_tasks(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
    conversation_id: Option<String>,
    running_only: Option<bool>,
) -> Vec<crustagent_core::tools::task_registry::TaskSnapshot> {
    state.terminals.tasks().list_tasks(
        workspace_id.as_deref(),
        conversation_id.as_deref(),
        running_only.unwrap_or(false),
    )
}

#[tauri::command]
pub fn dismiss_terminal_task(state: State<'_, AppState>, task_id: String) -> bool {
    state.terminals.tasks().dismiss_finished(&task_id)
}

#[derive(Debug, Serialize)]
pub struct ProjectTerminalHistoryItem {
    pub conversation_id: String,
    pub conversation_title: String,
    pub tool_run_id: String,
    pub status: String,
    pub duration_ms: Option<i64>,
    pub args_json: String,
    pub result_json: Option<String>,
    pub created_at: String,
}

#[tauri::command]
pub fn list_workspace_terminal_history(
    state: State<'_, AppState>,
    workspace_id: String,
    limit: Option<usize>,
) -> IpcResult<Vec<ProjectTerminalHistoryItem>> {
    let cap = limit.unwrap_or(100).clamp(1, 200);
    let convs = state
        .db
        .list_conversations(&workspace_id, None)
        .map_err(|e| map_err(e, &state.redactor))?;
    let mut items = Vec::new();
    for conv in convs {
        let Ok(runs) = state.db.list_tool_runs(&conv.id) else {
            continue;
        };
        for r in runs {
            if r.tool_name != "run_command" {
                continue;
            }
            items.push(ProjectTerminalHistoryItem {
                conversation_id: conv.id.clone(),
                conversation_title: conv.title.clone(),
                tool_run_id: r.id,
                status: r.status,
                duration_ms: r.duration_ms,
                args_json: r.args_json,
                result_json: r.result_json,
                created_at: r.created_at,
            });
        }
    }
    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    items.truncate(cap);
    Ok(items)
}

#[tauri::command]
pub fn resolve_question(
    state: State<'_, AppState>,
    question_id: String,
    resolution: crustagent_core::tools::ask_question::QuestionResolution,
) -> IpcResult<bool> {
    state
        .gate
        .questions()
        .resolve(&question_id, resolution)
        .map_err(|e| map_err(e, &state.redactor))
}
