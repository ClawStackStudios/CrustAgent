use tauri::State;

use crustagent_core::error::CoreError;
use crustagent_core::events::{EventSink, HarnessEvent};
use crustagent_core::tools::pty_session::PtySnapshot;

use crate::ipc::{map_err, AppState, IpcResult};

#[tauri::command]
pub async fn pty_spawn(
    state: State<'_, AppState>,
    workspace_id: String,
    conversation_id: Option<String>,
    cols: u16,
    rows: u16,
) -> IpcResult<PtySnapshot> {
    let ws = state
        .db
        .get_workspace(&workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let cwd = std::path::Path::new(&ws.root_path)
        .canonicalize()
        .map_err(|e| map_err(CoreError::Io(e.to_string()), &state.redactor))?;

    let sink_out = state.event_sink.clone();
    let sink_exit = state.event_sink.clone();
    state
        .terminals
        .ptys()
        .spawn(
            &workspace_id,
            conversation_id.as_deref(),
            &cwd,
            cols,
            rows,
            move |pty_id, data_b64| {
                sink_out.emit(HarnessEvent::PtyOutput {
                    pty_id: pty_id.to_string(),
                    data_b64: data_b64.to_string(),
                });
            },
            move |pty_id, exit_code| {
                sink_exit.emit(HarnessEvent::PtyExited {
                    pty_id: pty_id.to_string(),
                    exit_code,
                });
            },
        )
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn pty_write(state: State<'_, AppState>, pty_id: String, data: String) -> IpcResult<()> {
    state
        .terminals
        .ptys()
        .write(&pty_id, data.as_bytes())
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn pty_resize(
    state: State<'_, AppState>,
    pty_id: String,
    cols: u16,
    rows: u16,
) -> IpcResult<()> {
    state
        .terminals
        .ptys()
        .resize(&pty_id, cols, rows)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn pty_close(state: State<'_, AppState>, pty_id: String) -> IpcResult<bool> {
    state
        .terminals
        .ptys()
        .close(&pty_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn pty_list(state: State<'_, AppState>, workspace_id: Option<String>) -> Vec<PtySnapshot> {
    state.terminals.ptys().list(workspace_id.as_deref())
}
