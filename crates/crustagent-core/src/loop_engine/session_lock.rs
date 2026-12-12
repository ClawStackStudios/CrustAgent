use std::path::Path;

use crate::brain::customizations::{load_customizations, load_skill_by_name, LoadedSkill};
use crate::brain::db::BrainDb;
use crate::brain::history::{
    read_history_filtered, resolve_effective_user_profile, upsert_history_entry, HistoryEntry,
};
use crate::brain::session_story::ensure_session_story_initialized;
use crate::brain::transcript::{append_transcript_step, TranscriptStepType};
use crate::brain::types::{ConversationRecord, SessionMode, WorkspaceRecord};
use crate::brain::BrainPaths;
use crate::error::CoreResult;
use crate::events::{EventSink, HarnessEvent};
use crate::loop_engine::context::{EphemeralNudge, SessionContextExtras};
use crate::security::boundary::WorkspaceBoundary;
use crate::security::redactor::Redactor;

#[allow(clippy::too_many_arguments)]
pub fn prepare_turn_session(
    db: &BrainDb,
    paths: &BrainPaths,
    redactor: &Redactor,
    sink: &dyn EventSink,
    ws: &WorkspaceRecord,
    mut conv: ConversationRecord,
    trimmed_input: &str,
) -> CoreResult<(ConversationRecord, Option<LoadedSkill>)> {
    let conv_id = conv.id.clone();
    let _ = ensure_session_story_initialized(paths, &conv_id, &ws.name, &conv.created_at);
    let _ = append_transcript_step(
        paths,
        redactor,
        &conv_id,
        TranscriptStepType::UserInput,
        trimmed_input,
        None,
        Vec::new(),
        "ok",
    );

    let mut invoked_skill: Option<LoadedSkill> = None;
    if let Some(rest) = trimmed_input.strip_prefix('/') {
        let mut parts = rest.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("").trim();
        let arg_rest = parts.next().map(str::trim).filter(|s| !s.is_empty());
        if !cmd.is_empty() {
            if cmd.eq_ignore_ascii_case("session-open") {
                conv = db.set_conversation_session_mode(
                    &conv_id,
                    SessionMode::ReconstructionLocked,
                    arg_rest,
                )?;
                sink.emit(HarnessEvent::SessionModeChanged {
                    conversation_id: conv_id.clone(),
                    session_mode: SessionMode::ReconstructionLocked,
                    session_intent: conv.session_intent.clone(),
                });
            }
            if let Ok(sk) = load_skill_by_name(paths, Path::new(&ws.root_path), cmd) {
                invoked_skill = Some(sk);
            }
        }
    } else if conv.session_mode == SessionMode::ReconstructionAwaitingConfirm {
        conv = db.set_conversation_session_mode(&conv_id, SessionMode::Normal, None)?;
        sink.emit(HarnessEvent::SessionModeChanged {
            conversation_id: conv_id,
            session_mode: SessionMode::Normal,
            session_intent: None,
        });
    }

    Ok((conv, invoked_skill))
}

pub fn sync_history_after_user_msg(
    db: &BrainDb,
    paths: &BrainPaths,
    ws: &WorkspaceRecord,
    conv_id: &str,
) {
    if let Ok(conv) = db.get_conversation(conv_id) {
        let user_name = resolve_effective_user_profile(paths, conv_id).map(|p| p.user_name);
        let _ = upsert_history_entry(
            paths,
            &HistoryEntry {
                id: conv.id,
                user_name,
                workspace: ws.root_path.clone(),
                workspace_id: ws.id.clone(),
                title: conv.title,
                started_at: conv.created_at,
                last_active_at: conv.updated_at,
                story_path: paths.conversation_story_path(conv_id).display().to_string(),
            },
        );
    }
}

pub fn build_session_context_extras(
    db: &BrainDb,
    paths: &BrainPaths,
    ws: &WorkspaceRecord,
    conv: &ConversationRecord,
    boundary: &WorkspaceBoundary,
    active_skill: Option<LoadedSkill>,
) -> SessionContextExtras {
    let session_story_md =
        ensure_session_story_initialized(paths, &conv.id, &ws.name, &conv.created_at)
            .unwrap_or_default();
    SessionContextExtras {
        customizations: load_customizations(paths, boundary.workspace_root()),
        session_mode: Some(conv.session_mode),
        session_intent: conv.session_intent.clone(),
        user_profile: resolve_effective_user_profile(paths, &conv.id),
        session_story_md,
        active_artifacts: db.list_artifacts(&conv.id).unwrap_or_default(),
        recent_sessions: read_history_filtered(paths, Some(&ws.id), None, 8).unwrap_or_default(),
        recent_workspace_artifacts: db.list_workspace_artifacts(&ws.id, 10).unwrap_or_default(),
        active_skill,
    }
}

/// Evaluate `/session-open` Stop-hook when the model tries to end a turn without tool calls.
/// Returns `Some(EphemeralNudge)` to block premature termination and force another loop step.
pub fn evaluate_reconstruction_stop_hook(
    db: &BrainDb,
    sink: &dyn EventSink,
    conversation_id: &str,
    assistant_text: &str,
    strikes: &mut usize,
) -> CoreResult<Option<EphemeralNudge>> {
    let conv_after = db.get_conversation(conversation_id)?;
    if conv_after.session_mode != SessionMode::ReconstructionLocked {
        return Ok(None);
    }
    let has_report = assistant_text.contains("## Context Reconstruction");
    let lower = assistant_text.to_ascii_lowercase();
    let asking_name =
        lower.contains("what's your name") || lower.contains("what is your name");
    if has_report {
        let _ = db.set_conversation_session_mode(
            conversation_id,
            SessionMode::ReconstructionAwaitingConfirm,
            conv_after.session_intent.as_deref(),
        );
        sink.emit(HarnessEvent::SessionModeChanged {
            conversation_id: conversation_id.to_string(),
            session_mode: SessionMode::ReconstructionAwaitingConfirm,
            session_intent: conv_after.session_intent,
        });
        Ok(None)
    } else if !asking_name && *strikes < 3 {
        *strikes += 1;
        Ok(Some(EphemeralNudge {
            names: vec!["Session Open Stop-Hook".into()],
            kind: "session_open_lock".into(),
            prompt: "STOP INTERCEPTED (/session-open lock): You have not emitted the verbatim `## Context Reconstruction` report yet. Walk backwards (`brain_read_story` -> `list_artifacts`/`read_artifact` -> `brain_read_transcript(tail=20)`) and output `## Context Reconstruction` before stopping.".into(),
        }))
    } else {
        Ok(None)
    }
}
