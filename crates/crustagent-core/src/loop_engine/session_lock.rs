use std::collections::HashSet;
use std::path::Path;

use serde::Serialize;

use crate::brain::bootstrap_budget::load_global_core_files;
use crate::brain::customizations::{
    discover_skills, extract_manual_rule_mentions, load_customizations, load_manual_rule,
    load_skill_by_name, match_glob_rules, LoadedRule, LoadedSkill,
};
use crate::brain::db::BrainDb;
use crate::brain::history::{
    read_history_filtered, resolve_effective_user_profile, upsert_history_entry, HistoryEntry,
};
use crate::brain::session_story::ensure_session_story_initialized;
use crate::brain::transcript::{append_transcript_step, TranscriptStepType};
use crate::brain::types::{ConversationRecord, SessionMode, WorkspaceRecord};
use crate::brain::workflows::{discover_workflows, load_workflow_by_name, LoadedWorkflow};
use crate::brain::BrainPaths;
use crate::error::CoreResult;
use crate::events::{EventSink, HarnessEvent};
use crate::loop_engine::context::{EphemeralNudge, SessionContextExtras};
use crate::security::boundary::WorkspaceBoundary;
use crate::security::redactor::Redactor;

const BUILTIN_SLASH_CMDS: &[(&str, &str, Option<&str>)] = &[
    ("goal", "Run autonomous goal loop until verified complete", Some("<objective>")),
    ("cancel-goal", "Cancel the active /goal loop", None),
    ("plan", "Enter read-only planning mode until plan artifact is ready", Some("[objective]")),
    ("session-open", "Reconstruct prior session context before acting", Some("[intent]")),
    ("compact", "Compact conversation history into a rolling checkpoint", Some("[focus-note]")),
    ("dream", "Run cross-conversation Dreamer to surface habits and cleanup proposals", None),
    ("distill", "Reverse-engineer session or corpus into a skill or plugin", Some("[skill|plugin] [session|corpus]")),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlashTier { BuiltIn, Workflow, Skill, Plain }

#[derive(Debug, Clone)]
pub enum SlashRoute {
    BuiltIn { cmd: String, args: Option<String> },
    Workflow { workflow: LoadedWorkflow, args: Option<String> },
    Skill { skill: LoadedSkill, args: Option<String> },
    Plain,
}

impl SlashRoute {
    pub fn tier(&self) -> SlashTier {
        match self {
            Self::BuiltIn { .. } => SlashTier::BuiltIn, Self::Workflow { .. } => SlashTier::Workflow,
            Self::Skill { .. } => SlashTier::Skill, Self::Plain => SlashTier::Plain,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SlashCommandEntry {
    pub name: String,
    pub tier: String,  // "built_in" | "workflow" | "skill"
    pub scope: String, // "builtin" | "global" | "workspace" | "plugin"
    pub description: String,
    pub argument_hint: Option<String>,
}

/// Unified 4-tier Slash Command Router: `Built-in > Workflow > Skill > Plain`.
pub fn route_slash_command(paths: &BrainPaths, workspace_root: &Path, input: &str) -> SlashRoute {
    let Some(rest) = input.trim().strip_prefix('/') else { return SlashRoute::Plain; };
    let mut parts = rest.splitn(2, char::is_whitespace);
    let cmd = parts.next().unwrap_or("").trim();
    if cmd.is_empty() { return SlashRoute::Plain; }
    let args = parts.next().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
    let lower = cmd.to_ascii_lowercase();

    if BUILTIN_SLASH_CMDS.iter().any(|(n, _, _)| *n == lower) { return SlashRoute::BuiltIn { cmd: lower, args }; }
    if let Ok(workflow) = load_workflow_by_name(paths, workspace_root, cmd) { return SlashRoute::Workflow { workflow, args }; }
    if let Ok(skill) = load_skill_by_name(paths, workspace_root, cmd) { return SlashRoute::Skill { skill, args }; }
    SlashRoute::Plain
}

pub fn list_slash_commands(paths: &BrainPaths, workspace_root: &Path) -> Vec<SlashCommandEntry> {
    let mut out: Vec<SlashCommandEntry> = BUILTIN_SLASH_CMDS
        .iter()
        .map(|(name, desc, hint)| SlashCommandEntry {
            name: (*name).to_string(),
            tier: "built_in".to_string(),
            scope: "builtin".to_string(),
            description: (*desc).to_string(),
            argument_hint: hint.map(str::to_string),
        })
        .collect();

    for wf in discover_workflows(paths, workspace_root) {
        out.push(SlashCommandEntry { name: wf.name, tier: "workflow".into(), scope: wf.scope, description: wf.description, argument_hint: wf.argument_hint });
    }
    for sk in discover_skills(paths, workspace_root) {
        out.push(SlashCommandEntry { name: sk.name, tier: "skill".into(), scope: sk.scope, description: sk.description, argument_hint: sk.argument_hint });
    }
    out
}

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
        paths, redactor, &conv_id, TranscriptStepType::UserInput,
        trimmed_input, None, Vec::new(), "ok",
    );

    let mut invoked_skill: Option<LoadedSkill> = None;
    match route_slash_command(paths, Path::new(&ws.root_path), trimmed_input) {
        SlashRoute::BuiltIn { cmd, args } if cmd == "session-open" => {
            conv = db.set_conversation_session_mode(&conv_id, SessionMode::ReconstructionLocked, args.as_deref())?;
            sink.emit(HarnessEvent::SessionModeChanged { conversation_id: conv_id, session_mode: SessionMode::ReconstructionLocked, session_intent: conv.session_intent.clone() });
        }
        SlashRoute::Skill { skill, .. } => invoked_skill = Some(skill),
        SlashRoute::BuiltIn { .. } | SlashRoute::Workflow { .. } => {}
        SlashRoute::Plain if conv.session_mode == SessionMode::ReconstructionAwaitingConfirm => {
            conv = db.set_conversation_session_mode(&conv_id, SessionMode::Normal, None)?;
            sink.emit(HarnessEvent::SessionModeChanged { conversation_id: conv_id, session_mode: SessionMode::Normal, session_intent: None });
        }
        SlashRoute::Plain => {}
    }

    Ok((conv, invoked_skill))
}

pub fn sync_history_after_user_msg(db: &BrainDb, paths: &BrainPaths, ws: &WorkspaceRecord, conv_id: &str) {
    if let Ok(conv) = db.get_conversation(conv_id) {
        let user_name = resolve_effective_user_profile(paths, conv_id).map(|p| p.user_name);
        let _ = upsert_history_entry(paths, &HistoryEntry {
            id: conv.id, user_name, workspace: ws.root_path.clone(), workspace_id: ws.id.clone(),
            title: conv.title, started_at: conv.created_at, last_active_at: conv.updated_at,
            story_path: paths.conversation_story_path(conv_id).display().to_string(),
        });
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
    let ws_root = boundary.workspace_root();
    let customizations = load_customizations(paths, ws_root);
    let workflows = discover_workflows(paths, ws_root);
    let session_story_md = ensure_session_story_initialized(paths, &conv.id, &ws.name, &conv.created_at).unwrap_or_default();

    let latest_user_msg = db.list_messages(&conv.id, None).ok()
        .and_then(|msgs| msgs.into_iter().rev().find(|m| m.role == "user").map(|m| m.content));

    let active_workflow = latest_user_msg.as_deref().and_then(|txt| {
        match route_slash_command(paths, ws_root, txt) {
            SlashRoute::Workflow { workflow, args } => Some((workflow, args)),
            _ => None,
        }
    });

    let manual_rules: Vec<LoadedRule> = latest_user_msg.as_deref()
        .map(|txt| extract_manual_rule_mentions(txt).into_iter().filter_map(|n| load_manual_rule(paths, ws_root, &n)).collect())
        .unwrap_or_default();

    let active_paths = collect_active_paths(db, &conv.id, latest_user_msg.as_deref());
    let matched_glob_rules = match_glob_rules(&customizations.rules, &active_paths, ws_root);

    let is_global_session = paths.is_global_workspace_root(&ws.root_path);
    let scope_ws = (!is_global_session).then_some(ws.id.as_str());

    SessionContextExtras {
        customizations,
        core_files: load_global_core_files(paths),
        workflows,
        session_mode: Some(conv.session_mode), session_intent: conv.session_intent.clone(),
        plan_locked: conv.plan_mode.is_locked(),
        is_global_session,
        user_profile: resolve_effective_user_profile(paths, &conv.id), session_story_md,
        suppress_story_orbit: false,
        memory_index: crate::tools::memory_tools::render_memory_index(
            db,
            scope_ws,
            crate::tools::memory_tools::MEMORY_INDEX_MAX_CHARS,
        ),
        active_artifacts: db.list_artifacts(&conv.id).unwrap_or_default(),
        suppress_active_artifacts: false,
        recent_sessions: read_history_filtered(paths, scope_ws, None, if is_global_session { 12 } else { 8 }).unwrap_or_default(),
        recent_workspace_artifacts: db.list_workspace_artifacts(&ws.id, 10).unwrap_or_default(),
        active_skill, active_workflow, matched_glob_rules, manual_rules,
        task_evidence: crate::loop_engine::task_evidence::inspect_task_evidence(db, paths, &conv.id).ok(),
    }
}

fn collect_active_paths(db: &BrainDb, conv_id: &str, latest_user_msg: Option<&str>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    if let Ok(runs) = db.list_tool_runs(conv_id) {
        for run in runs.iter().rev().take(20) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&run.args_json) {
                for key in ["path", "TargetFile", "AbsolutePath", "file_path"] {
                    if let Some(p) = val.get(key).and_then(|v| v.as_str()) {
                        if seen.insert(p.to_string()) { out.push(p.to_string()); }
                    }
                }
            }
        }
    }
    if let Some(msg) = latest_user_msg {
        for tok in msg.split_whitespace() {
            if let Some(p) = tok.strip_prefix('@') {
                if !p.starts_with("rule:") && !p.starts_with('[') && seen.insert(p.to_string()) {
                    out.push(p.to_string());
                }
            }
        }
    }
    out
}

pub fn evaluate_reconstruction_stop_hook(
    db: &BrainDb, sink: &dyn EventSink, conversation_id: &str, assistant_text: &str, strikes: &mut usize,
) -> CoreResult<Option<EphemeralNudge>> {
    let conv_after = db.get_conversation(conversation_id)?;
    if conv_after.session_mode != SessionMode::ReconstructionLocked {
        return Ok(None);
    }
    let has_report = assistant_text.contains("## Context Reconstruction");
    let lower = assistant_text.to_ascii_lowercase();
    let asking_name = lower.contains("what's your name") || lower.contains("what is your name");
    if has_report {
        let _ = db.set_conversation_session_mode(conversation_id, SessionMode::ReconstructionAwaitingConfirm, conv_after.session_intent.as_deref());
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn four_tier_slash_router_enforces_builtin_gt_workflow_gt_skill_gt_plain() {
        let tmp = TempDir::new().unwrap();
        let paths = BrainPaths::from_root(tmp.path().join("home/brain"));
        paths.bootstrap().unwrap();
        let ws = tmp.path().join("ws");
        fs::create_dir_all(ws.join(".crustagent/workflows")).unwrap();
        fs::create_dir_all(ws.join(".crustagent/skills/goal")).unwrap();
        fs::create_dir_all(ws.join(".crustagent/skills/deploy")).unwrap();

        // Built-in `/goal` cannot be shadowed by skill/workflow
        fs::write(ws.join(".crustagent/workflows/goal.md"), "---\ndescription: fake\n---\n1. nope").unwrap();
        fs::write(ws.join(".crustagent/skills/goal/SKILL.md"), "---\nname: goal\n---\nnope").unwrap();
        assert_eq!(route_slash_command(&paths, &ws, "/goal ship it").tier(), SlashTier::BuiltIn);

        // Workflow beats Skill on `/deploy`
        fs::write(ws.join(".crustagent/workflows/deploy.md"), "---\ndescription: wf\n---\n1. run").unwrap();
        fs::write(ws.join(".crustagent/skills/deploy/SKILL.md"), "---\nname: deploy\n---\nskill").unwrap();
        assert_eq!(route_slash_command(&paths, &ws, "/deploy prod").tier(), SlashTier::Workflow);

        // Unknown command falls through to Plain
        assert_eq!(route_slash_command(&paths, &ws, "/unknown-cmd").tier(), SlashTier::Plain);
    }
}
