use serde::{Deserialize, Serialize};
use tauri::State;
use zeroize::Zeroizing;

use crustagent_core::brain::types::{
    AppSettings, ClassifierConditionRecord, ClassifierMode, CustomNudgeRecord, DreamerConfig,
    GitAttributionConfig, NudgeCadenceType, PermissionMode, ReasoningEffort,
};
use crustagent_core::error::CoreError;
use crustagent_core::gate::classifier::{resolve_option4 as core_resolve_option4, Option4Resolution};
use crustagent_core::loop_engine::nudges::{builtin_nudge_descriptors, BuiltinNudgeDescriptor};
use crustagent_core::openrouter::models::ModelInfo;
use crustagent_core::security::keyring::{ApiKey, ApiKeyStatus, VaultUnlockMode};
use crustagent_core::security::web_policy::{WebPermissionRuleRecord, WebRuleAction};

use crate::ipc::{map_err, AppState, IpcResult};

#[tauri::command]
pub async fn get_api_key_status(state: State<'_, AppState>) -> IpcResult<ApiKeyStatus> {
    Ok(state.secrets.status().await)
}

#[tauri::command]
pub async fn set_api_key(state: State<'_, AppState>, key: String) -> IpcResult<ApiKeyStatus> {
    let parsed = ApiKey::parse(Zeroizing::new(key)).map_err(|e| map_err(e, &state.redactor))?;
    state
        .secrets
        .set_api_key(parsed)
        .await
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub async fn set_api_key_vault(
    state: State<'_, AppState>,
    key: String,
    mode: VaultUnlockMode,
    passphrase: Option<String>,
) -> IpcResult<ApiKeyStatus> {
    let parsed = ApiKey::parse(Zeroizing::new(key)).map_err(|e| map_err(e, &state.redactor))?;
    let pass = passphrase.map(Zeroizing::new);
    state
        .secrets
        .set_api_key_vault(parsed, mode, pass)
        .await
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub async fn unlock_vault(
    state: State<'_, AppState>,
    passphrase: String,
) -> IpcResult<ApiKeyStatus> {
    state
        .secrets
        .unlock_vault(Zeroizing::new(passphrase))
        .await
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub async fn lock_vault(state: State<'_, AppState>) -> IpcResult<ApiKeyStatus> {
    state
        .secrets
        .lock_vault()
        .await
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub async fn delete_api_key(state: State<'_, AppState>) -> IpcResult<ApiKeyStatus> {
    state
        .secrets
        .delete_api_key()
        .await
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub async fn list_models(
    state: State<'_, AppState>,
    force_refresh: bool,
) -> IpcResult<Vec<ModelInfo>> {
    if !force_refresh {
        if let Ok(guard) = state.models_cache.read() {
            if !guard.is_empty() {
                return Ok(guard.clone());
            }
        }
    }

    let models = state
        .llm
        .fetch_models()
        .await
        .map_err(|e| map_err(e, &state.redactor))?;

    if let Ok(json) = serde_json::to_string(&models) {
        let _ = state.db.set_setting_json("openrouter_models_cache", &json);
    }
    if let Ok(mut guard) = state.models_cache.write() {
        *guard = models.clone();
    }
    Ok(models)
}

#[tauri::command]
pub async fn list_decision_models(
    state: State<'_, AppState>,
    force_refresh: bool,
) -> IpcResult<Vec<ModelInfo>> {
    if !force_refresh {
        if let Ok(guard) = state.decision_models_cache.read() {
            if !guard.is_empty() {
                return Ok(guard.clone());
            }
        }
    }

    let models = state
        .decisions
        .fetch_decision_models()
        .await
        .map_err(|e| map_err(e, &state.redactor))?;

    if let Ok(json) = serde_json::to_string(&models) {
        let _ = state
            .db
            .set_setting_json("openrouter_decision_models_cache", &json);
    }
    if let Ok(mut guard) = state.decision_models_cache.write() {
        *guard = models.clone();
    }
    Ok(models)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> IpcResult<AppSettings> {
    state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))
}

#[derive(Debug, Deserialize)]
pub struct AppSettingsPatch {
    pub default_model_id: Option<String>,
    pub global_permission_mode: Option<PermissionMode>,
    pub compaction_threshold_pct: Option<u8>,
    pub favorite_model_ids: Option<Vec<String>>,
    pub classifier_mode: Option<ClassifierMode>,
    pub classifier_model_id: Option<String>,
    pub decision_model_enabled: Option<bool>,
    pub decision_model_id: Option<String>,
    pub reasoning_effort: Option<ReasoningEffort>,
    pub dreamer: Option<DreamerConfig>,
    pub git_attribution: Option<GitAttributionConfig>,
}

#[tauri::command]
pub fn update_settings(
    state: State<'_, AppState>,
    patch: AppSettingsPatch,
) -> IpcResult<AppSettings> {
    let mut settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    if let Some(m) = patch.default_model_id {
        settings.default_model_id = if m.trim().is_empty() { None } else { Some(m) };
    }
    if let Some(mode) = patch.global_permission_mode {
        settings.global_permission_mode = mode;
    }
    if let Some(pct) = patch.compaction_threshold_pct {
        settings.compaction_threshold_pct = pct.clamp(50, 90);
    }
    if let Some(favs) = patch.favorite_model_ids {
        settings.favorite_model_ids = favs;
    }
    if let Some(cm) = patch.classifier_mode {
        settings.classifier_mode = cm;
    }
    if let Some(cm_id) = patch.classifier_model_id {
        settings.classifier_model_id = if cm_id.trim().is_empty() { None } else { Some(cm_id) };
    }
    if let Some(enabled) = patch.decision_model_enabled {
        settings.decision_model_enabled = enabled;
    }
    if let Some(dm_id) = patch.decision_model_id {
        settings.decision_model_id = if dm_id.trim().is_empty() { None } else { Some(dm_id) };
    }
    if let Some(effort) = patch.reasoning_effort {
        settings.reasoning_effort = effort;
    }
    if let Some(dreamer) = patch.dreamer {
        settings.dreamer = dreamer;
    }
    if let Some(mut attr) = patch.git_attribution {
        attr.author_name = crustagent_core::tools::git_attribution::sanitize_trailer_token(&attr.author_name);
        attr.author_email = crustagent_core::tools::git_attribution::sanitize_trailer_token(&attr.author_email);
        settings.git_attribution = attr;
    }
    state
        .db
        .save_app_settings(&settings)
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(settings)
}

#[derive(Debug, Serialize)]
pub struct NudgesPayload {
    pub builtin: Vec<BuiltinNudgeDescriptor>,
    pub custom: Vec<CustomNudgeRecord>,
}

#[tauri::command]
pub fn list_nudges(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
) -> IpcResult<NudgesPayload> {
    let custom = state
        .db
        .list_custom_nudges(workspace_id.as_deref())
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(NudgesPayload {
        builtin: builtin_nudge_descriptors(),
        custom,
    })
}

#[derive(Debug, Deserialize)]
pub struct UpsertCustomNudgeInput {
    pub id: Option<String>,
    pub workspace_id: Option<String>,
    pub name: String,
    pub prompt: String,
    pub cadence_type: NudgeCadenceType,
    pub cadence_value: i64,
    pub enabled: bool,
}

#[tauri::command]
pub fn upsert_custom_nudge(
    state: State<'_, AppState>,
    input: UpsertCustomNudgeInput,
) -> IpcResult<CustomNudgeRecord> {
    state
        .db
        .upsert_custom_nudge(
            input.id.as_deref(),
            input.workspace_id.as_deref(),
            input.name.trim(),
            input.prompt.trim(),
            input.cadence_type,
            input.cadence_value,
            input.enabled,
        )
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn delete_custom_nudge(state: State<'_, AppState>, id: String) -> IpcResult<()> {
    state
        .db
        .delete_custom_nudge(&id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn list_web_rules(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
) -> IpcResult<Vec<WebPermissionRuleRecord>> {
    state
        .db
        .list_web_permission_rules(workspace_id.as_deref())
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn add_web_rule(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
    action: WebRuleAction,
    pattern: String,
) -> IpcResult<WebPermissionRuleRecord> {
    state
        .db
        .upsert_web_permission_rule(workspace_id.as_deref(), action, &pattern)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn delete_web_rule(state: State<'_, AppState>, id: String) -> IpcResult<()> {
    state
        .db
        .delete_web_permission_rule(&id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn list_classifier_conditions(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
) -> IpcResult<Vec<ClassifierConditionRecord>> {
    state
        .db
        .list_classifier_conditions(workspace_id.as_deref())
        .map_err(|e| map_err(e, &state.redactor))
}

#[derive(Debug, Deserialize)]
pub struct AddClassifierConditionInput {
    pub workspace_id: Option<String>,
    pub tool_matcher: String,
    pub condition_kind: String,
    pub pattern: String,
    pub action: String,
    pub description: String,
}

#[tauri::command]
pub fn add_classifier_condition(
    state: State<'_, AppState>,
    input: AddClassifierConditionInput,
) -> IpcResult<ClassifierConditionRecord> {
    state
        .db
        .add_classifier_condition(
            input.workspace_id.as_deref(),
            &input.tool_matcher,
            &input.condition_kind,
            &input.pattern,
            &input.action,
            &input.description,
        )
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn delete_classifier_condition(state: State<'_, AppState>, id: String) -> IpcResult<()> {
    state
        .db
        .delete_classifier_condition(&id)
        .map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub fn clear_session_whitelist(
    state: State<'_, AppState>,
    conversation_id: Option<String>,
) -> IpcResult<()> {
    match conversation_id.as_deref() {
        Some(cid) => state.gate.clear_session_whitelist(cid),
        None => state.gate.clear_all_session_whitelists(),
    }
    Ok(())
}

#[tauri::command]
pub async fn resolve_option4(
    state: State<'_, AppState>,
    tool_name: String,
    target: String,
    raw_input: String,
) -> IpcResult<Option4Resolution> {
    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    Ok(core_resolve_option4(
        settings.classifier_mode,
        settings.classifier_model_id.as_deref(),
        Some(state.llm.as_ref()),
        &tool_name,
        &target,
        &raw_input,
        state.shutdown_token.child_token(),
    )
    .await)
}

#[derive(Debug, Serialize)]
pub struct ModelTestResult {
    pub ok: bool,
    pub model_id: String,
    pub latency_ms: u64,
    pub detail: String,
}

#[tauri::command]
pub async fn test_chat_model(
    state: State<'_, AppState>,
    model_id: String,
) -> IpcResult<ModelTestResult> {
    use crustagent_core::openrouter::sse::StreamEvent;
    use crustagent_core::openrouter::{ChatRequest, WireMessage};
    use std::time::{Duration, Instant};
    use tokio::sync::mpsc;

    let trimmed = model_id.trim().to_string();
    if trimmed.is_empty() {
        return Err(map_err(CoreError::Validation("Select a model first.".into()), &state.redactor));
    }
    let started = Instant::now();
    let req = ChatRequest {
        model: trimmed.clone(),
        stream: true,
        tools: None,
        usage: None,
        reasoning: None,
        messages: vec![WireMessage {
            role: "user".into(),
            content: Some("Reply with exactly: OK".into()),
            tool_calls: None,
            tool_call_id: None,
            reasoning_details: None,
        }],
    };
    let (tx, mut rx) = mpsc::channel(64);
    let mut text = String::new();
    let mut reasoning_chars = 0usize;
    let cancel = state.shutdown_token.child_token();
    let stream_fut = state.llm.stream_chat(req, cancel.clone(), tx);
    let drain_fut = async {
        while let Some(ev) = rx.recv().await {
            match ev {
                StreamEvent::TextDelta(t) => text.push_str(&t),
                StreamEvent::ReasoningDelta(r) => reasoning_chars += r.len(),
                _ => {}
            }
        }
    };
    let res = tokio::time::timeout(Duration::from_secs(15), async {
        tokio::join!(stream_fut, drain_fut).0
    })
    .await;
    let latency_ms = started.elapsed().as_millis() as u64;
    match res {
        Ok(Ok(())) => {
            let preview: String = state.redactor.redact(text.trim()).chars().take(120).collect();
            let detail = if preview.is_empty() {
                format!("Connected (no text delta; {reasoning_chars} reasoning chars)")
            } else {
                preview
            };
            Ok(ModelTestResult { ok: true, model_id: trimmed, latency_ms, detail })
        }
        Ok(Err(e)) => Ok(ModelTestResult {
            ok: false,
            model_id: trimmed,
            latency_ms,
            detail: state.redactor.redact(&e.to_string()),
        }),
        Err(_) => {
            cancel.cancel();
            Ok(ModelTestResult {
                ok: false,
                model_id: trimmed,
                latency_ms,
                detail: "Timed out after 15s".into(),
            })
        }
    }
}

#[tauri::command]
pub async fn test_decision_model(
    state: State<'_, AppState>,
    model_id: String,
) -> IpcResult<ModelTestResult> {
    use crustagent_core::openrouter::decisions::{DecisionQuestion, DecisionRequest};
    use std::collections::HashMap;
    use std::time::Instant;

    let trimmed = model_id.trim().to_string();
    if trimmed.is_empty() {
        return Err(map_err(CoreError::Validation("Select a decision model first.".into()), &state.redactor));
    }
    let started = Instant::now();
    let req = DecisionRequest {
        model: trimmed.clone(),
        state: serde_json::json!({ "text": "Health check ping: 2 + 2 equals 4." }),
        questions: HashMap::from([(
            "ping".to_string(),
            DecisionQuestion::Noul {
                instructions: "Is the arithmetic statement in text true?".into(),
            },
        )]),
    };
    let res = state
        .decisions
        .evaluate_decisions(req, state.shutdown_token.child_token())
        .await;
    let latency_ms = started.elapsed().as_millis() as u64;
    match res {
        Ok(resp) => {
            let p = resp.answers.get("ping").and_then(|a| a.as_noul());
            let detail = match p {
                Some(v) => format!("noul(ping) = {v:.2}"),
                None => format!("Decoded OK ({} answer(s))", resp.answers.len()),
            };
            Ok(ModelTestResult { ok: true, model_id: trimmed, latency_ms, detail })
        }
        Err(e) => Ok(ModelTestResult {
            ok: false,
            model_id: trimmed,
            latency_ms,
            detail: state.redactor.redact(&e.to_string()),
        }),
    }
}
