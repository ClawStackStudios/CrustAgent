use std::sync::atomic::Ordering;

use tauri::State;

use crustagent_core::brain::dreamer::{
    load_latest_dream_report, run_dream_pass_with_progress, save_dream_report, DreamProposalKind,
    DreamProposalStatus, DreamReport,
};
use crustagent_core::brain::story::ReflectUpdate;
use crustagent_core::error::CoreError;
use crustagent_core::events::{EventSink, HarnessEvent};

use crate::ipc::{map_err, AppState, IpcResult};

struct DreamRunGuard<'a>(&'a AppState);
impl Drop for DreamRunGuard<'_> {
    fn drop(&mut self) {
        self.0.dream_running.store(false, Ordering::SeqCst);
    }
}

#[tauri::command]
pub async fn run_corpus_dream(
    state: State<'_, AppState>,
    workspace_id: Option<String>,
) -> IpcResult<DreamReport> {
    if state.dream_running.swap(true, Ordering::SeqCst) {
        return Err(map_err(
            CoreError::Validation("Global Dreamer is already running.".into()),
            &state.redactor,
        ));
    }
    let _guard = DreamRunGuard(&state);

    let settings = state
        .db
        .load_app_settings()
        .map_err(|e| map_err(e, &state.redactor))?;
    let sink_p = state.event_sink.clone();
    let report = run_dream_pass_with_progress(
        &state.db,
        &state.paths,
        &*state.llm,
        &state.redactor,
        &settings,
        workspace_id.as_deref(),
        state.shutdown_token.child_token(),
        move |progress| {
            sink_p.emit(HarnessEvent::DreamProgress {
                model_id: progress.model_id,
                steps: progress.steps,
                chars_received: progress.chars_received,
                running: progress.running,
            });
        },
    )
    .await
    .map_err(|e| map_err(e, &state.redactor))?;

    state.event_sink.emit(HarnessEvent::DreamReportReady {
        proposal_count: report.proposals.len(),
    });
    Ok(report)
}

#[tauri::command]
pub fn get_latest_dream_report(state: State<'_, AppState>) -> IpcResult<Option<DreamReport>> {
    load_latest_dream_report(&state.paths).map_err(|e| map_err(e, &state.redactor))
}

#[tauri::command]
pub async fn apply_dream_proposal(
    state: State<'_, AppState>,
    proposal_id: String,
) -> IpcResult<DreamReport> {
    let mut report = load_latest_dream_report(&state.paths)
        .map_err(|e| map_err(e, &state.redactor))?
        .ok_or_else(|| map_err(CoreError::NotFound("dream_report.json".into()), &state.redactor))?;

    let prop = report
        .proposals
        .iter_mut()
        .find(|p| p.id == proposal_id)
        .ok_or_else(|| map_err(CoreError::NotFound(format!("proposal '{proposal_id}'")), &state.redactor))?;

    if prop.status != DreamProposalStatus::Pending {
        return Ok(report);
    }

    match &prop.action {
        DreamProposalKind::PromoteHabit {
            workspace_id,
            workspace_name,
            source_entry_id,
            summary,
            content,
            ..
        } => {
            state
                .brain
                .promote_entry(
                    Some(workspace_name),
                    source_entry_id.as_deref(),
                    None,
                    summary,
                    content,
                )
                .await
                .map_err(|e| map_err(e, &state.redactor))?;
            state.event_sink.emit(HarnessEvent::BrainUpdated {
                workspace_id: workspace_id.clone(),
                scope: "promoted".into(),
            });
        }
        DreamProposalKind::MergeOrUpdateStory {
            workspace_id,
            entry_id,
            new_summary,
            new_content,
            ..
        } => {
            state
                .brain
                .reflect_story(
                    workspace_id,
                    &[ReflectUpdate {
                        id: entry_id.clone(),
                        summary: Some(new_summary.clone()),
                        content: Some(new_content.clone()),
                        status: None,
                    }],
                )
                .await
                .map_err(|e| map_err(e, &state.redactor))?;
            state.event_sink.emit(HarnessEvent::BrainUpdated {
                workspace_id: workspace_id.clone(),
                scope: "story".into(),
            });
        }
        DreamProposalKind::ForgetStale {
            tier,
            workspace_id,
            entry_id,
            ..
        } => {
            state
                .brain
                .forget_entry(*tier, workspace_id.as_deref(), entry_id)
                .await
                .map_err(|e| map_err(e, &state.redactor))?;
            state.event_sink.emit(HarnessEvent::BrainUpdated {
                workspace_id: workspace_id.clone().unwrap_or_default(),
                scope: tier.as_str().to_string(),
            });
        }
        DreamProposalKind::SuggestWhitelistRule {
            workspace_id,
            tool_matcher,
            condition_kind,
            pattern,
            description,
        } => {
            state
                .db
                .add_classifier_condition(
                    Some(workspace_id),
                    tool_matcher,
                    condition_kind,
                    pattern,
                    "allow",
                    description,
                )
                .map_err(|e| map_err(e, &state.redactor))?;
        }
    }

    prop.status = DreamProposalStatus::Applied;
    save_dream_report(&state.paths, &report).map_err(|e| map_err(e, &state.redactor))?;
    Ok(report)
}

#[tauri::command]
pub fn dismiss_dream_proposal(
    state: State<'_, AppState>,
    proposal_id: String,
) -> IpcResult<DreamReport> {
    let mut report = load_latest_dream_report(&state.paths)
        .map_err(|e| map_err(e, &state.redactor))?
        .ok_or_else(|| map_err(CoreError::NotFound("dream_report.json".into()), &state.redactor))?;

    if let Some(prop) = report.proposals.iter_mut().find(|p| p.id == proposal_id) {
        prop.status = DreamProposalStatus::Dismissed;
        save_dream_report(&state.paths, &report).map_err(|e| map_err(e, &state.redactor))?;
    }
    Ok(report)
}
