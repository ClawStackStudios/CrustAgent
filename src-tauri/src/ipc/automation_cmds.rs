use std::sync::Arc;
use std::time::Duration;

use tauri::State;
use tokio_util::sync::CancellationToken;

use crustagent_core::automations::{
    AutomationRecord, AutomationRunRecord, CreateAutomationInput,
};
use crustagent_core::brain::db::BrainDb;
use crustagent_core::error::CoreError;
use crustagent_core::loop_engine::LoopEngine;
use crustagent_core::security::redactor::Redactor;

use crate::ipc::{map_err, AppState, IpcResult};

#[tauri::command]
pub fn list_automations(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
) -> IpcResult<Vec<AutomationRecord>> {
    state
        .db
        .list_automations(workspace_id.as_deref())
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn create_automation(
    state: State<'_, AppState>,
    input: CreateAutomationInput,
) -> IpcResult<AutomationRecord> {
    state
        .db
        .create_automation(&input)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn toggle_automation(
    state: State<'_, AppState>,
    automation_id: String,
    enabled: bool,
) -> IpcResult<AutomationRecord> {
    state
        .db
        .set_automation_enabled(&automation_id, enabled)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn delete_automation(
    state: State<'_, AppState>,
    automation_id: String,
) -> IpcResult<bool> {
    state
        .db
        .delete_automation(&automation_id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn list_automation_runs(
    state: State<'_, AppState>,
    automation_id: String,
    limit: Option<usize>,
) -> IpcResult<Vec<AutomationRunRecord>> {
    state
        .db
        .list_automation_runs(&automation_id, limit.unwrap_or(20).clamp(1, 100))
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub async fn run_automation_now(
    state: State<'_, AppState>,
    automation_id: String,
) -> IpcResult<AutomationRunRecord> {
    let auto = state
        .db
        .get_automation(&automation_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    dispatch_automation(
        &state.db,
        &state.loop_engine,
        &state.redactor,
        &auto,
        state.models_cache.read().ok().and_then(|g| g.first().map(|m| (m.id.clone(), m.context_length, m.supports_tools))),
        false,
    )
    .await
    .map_err(|e| map_err(e, &state.redactor))
}

/// Spawn the background 30s scheduler loop inside `AppState::bootstrap`.
/// Respects `shutdown_token`, keeps explicitly enabled automations armed across restarts,
/// and runs each automation under its workspace's configured permission mode.
pub fn spawn_scheduler(
    db: BrainDb,
    loop_engine: LoopEngine,
    redactor: Arc<Redactor>,
    shutdown: CancellationToken,
    models_lookup: impl Fn(&str) -> (u64, bool) + Send + Sync + 'static,
) {
    let _ = db.recover_interrupted_automation_runs();
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(Duration::from_secs(30));
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tokio::select! {
                biased;
                _ = shutdown.cancelled() => break,
                _ = ticker.tick() => {
                    let Ok(due) = db.list_due_automations_now() else {
                        continue;
                    };
                    for auto in due {
                        if shutdown.is_cancelled() {
                            break;
                        }
                        let default_model = db
                            .load_app_settings()
                            .ok()
                            .and_then(|s| s.default_model_id)
                            .unwrap_or_default();
                        let model_id = auto
                            .model_id
                            .clone()
                            .unwrap_or(default_model);
                        let (ctx_len, supports_tools) = models_lookup(&model_id);
                        let _ = dispatch_automation(
                            &db,
                            &loop_engine,
                            &redactor,
                            &auto,
                            Some((model_id, ctx_len, supports_tools)),
                            true,
                        )
                        .await;
                    }
                }
            }
        }
    });
}

async fn dispatch_automation(
    db: &BrainDb,
    loop_engine: &LoopEngine,
    _redactor: &Redactor,
    auto: &AutomationRecord,
    model_info: Option<(String, u64, bool)>,
    advance_schedule: bool,
) -> Result<AutomationRunRecord, CoreError> {
    let ws = db.get_workspace(&auto.workspace_id)?;
    let default_model = db
        .load_app_settings()
        .ok()
        .and_then(|s| s.default_model_id)
        .unwrap_or_default();
    let (model_id, ctx_len, supports_tools) = model_info.unwrap_or_else(|| {
        (auto.model_id.clone().unwrap_or(default_model), 128_000, true)
    });
    if model_id.trim().is_empty() {
        return db.record_automation_run(
            &auto.id,
            None,
            "skipped",
            Some("No model configured for automation"),
        );
    }

    let conv_id = if auto.conversation_mode == "same" {
        if let Some(existing) = auto.target_conversation_id.as_deref() {
            if db.get_conversation(existing).is_ok() {
                existing.to_string()
            } else {
                db.create_conversation(&ws.id, &auto.name, Some(&model_id))?.id
            }
        } else {
            db.create_conversation(&ws.id, &auto.name, Some(&model_id))?.id
        }
    } else {
        db.create_conversation(&ws.id, &auto.name, Some(&model_id))?.id
    };

    if loop_engine.has_active_turn(&conv_id) {
        return db.record_automation_run(
            &auto.id,
            Some(&conv_id),
            "skipped",
            Some("Target conversation already has an active turn"),
        );
    }

    if advance_schedule {
        let _ = db.mark_automation_triggered(auto, Some(&conv_id));
    }

    let engine = loop_engine.clone();
    let prompt = auto.prompt.clone();
    let conv_bg = conv_id.clone();
    tauri::async_runtime::spawn(async move {
        let _ = engine
            .run_user_turn(&conv_bg, &prompt, &model_id, ctx_len, supports_tools)
            .await;
    });
    db.record_automation_run(&auto.id, Some(&conv_id), "succeeded", Some("Triggered turn"))
}
