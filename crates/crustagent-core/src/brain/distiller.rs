use std::collections::HashMap;
use std::path::Path;

use serde_json::Value;

use crate::brain::customizations::discover_skills;
use crate::brain::db::BrainDb;
use crate::brain::plugins::discover_plugins;
use crate::brain::session_story::read_session_story;
use crate::brain::types::WorkspaceRecord;
use crate::brain::BrainPaths;
use crate::loop_engine::context::EphemeralNudge;
use crate::loop_engine::task_evidence::inspect_task_evidence;
use crate::tools::agent_edits::list_agent_edits;

const MAX_SESSION_STORY_CHARS: usize = 3_500;
const MAX_CORPUS_SESSIONS: usize = 20;
const MAX_CORPUS_STORY_EXCERPT: usize = 550;
const MAX_CORPUS_TOTAL_CHARS: usize = 12_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistillScope { Session, Corpus }

impl DistillScope {
    pub fn as_str(self) -> &'static str {
        match self { Self::Session => "session", Self::Corpus => "corpus" }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistillTarget { Auto, Skill, Plugin }

impl DistillTarget {
    pub fn as_str(self) -> &'static str {
        match self { Self::Auto => "auto", Self::Skill => "skill", Self::Plugin => "plugin" }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DistillArgs {
    pub scope: DistillScope,
    pub target: DistillTarget,
    pub focus: Option<String>,
}

/// Parses `/distill [skill|plugin] [session|corpus] [optional focus note]` in any token order.
pub fn parse_distill_args(raw: Option<&str>) -> DistillArgs {
    let mut scope = DistillScope::Session;
    let mut target = DistillTarget::Auto;
    let mut focus_tokens = Vec::new();

    if let Some(input) = raw {
        for tok in input.split_whitespace() {
            match tok.to_ascii_lowercase().as_str() {
                "session" | "--session" => scope = DistillScope::Session,
                "corpus" | "--corpus" => scope = DistillScope::Corpus,
                "skill" | "--skill" => target = DistillTarget::Skill,
                "plugin" | "--plugin" => target = DistillTarget::Plugin,
                _ => focus_tokens.push(tok),
            }
        }
    }

    let focus = if focus_tokens.is_empty() {
        None
    } else {
        Some(focus_tokens.join(" "))
    };
    DistillArgs { scope, target, focus }
}

fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max).collect();
    out.push_str("\n...(truncated)");
    out
}

fn extract_cmd(args_json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(args_json).ok()?;
    v.get("command").and_then(Value::as_str).map(|c| truncate_chars(c, 120))
}

fn format_existing_inventory(paths: &BrainPaths, ws_root: &Path) -> String {
    let skills: Vec<String> = discover_skills(paths, ws_root)
        .into_iter()
        .map(|s| format!("{} ({})", s.name, s.scope))
        .collect();
    let plugins: Vec<String> = discover_plugins(paths, ws_root)
        .into_iter()
        .map(|p| format!("{} ({}, enabled={})", p.name, p.scope, p.enabled))
        .collect();
    format!(
        "- Existing Skills: {}\n- Existing Plugins: {}\n",
        if skills.is_empty() { "none".into() } else { skills.join(", ") },
        if plugins.is_empty() { "none".into() } else { plugins.join(", ") }
    )
}

/// Deterministically harvests current-session telemetry (tool_runs, agent_edits, task_evidence, story).
pub fn harvest_session_evidence(
    db: &BrainDb,
    paths: &BrainPaths,
    ws: &WorkspaceRecord,
    conv_id: &str,
) -> String {
    let ws_root = Path::new(&ws.root_path);
    let mut out = String::from("### Harvested Session Evidence (Deterministic)\n");
    out.push_str(&format_existing_inventory(paths, ws_root));

    if let Ok(edits) = list_agent_edits(paths, conv_id) {
        if edits.is_empty() {
            out.push_str("- Agent Edits: none\n");
        } else {
            out.push_str("- Agent Edits:\n");
            for e in edits.iter().take(25) {
                out.push_str(&format!("  - `{}` (+{}/-{})\n", e.path, e.additions, e.deletions));
            }
        }
    }

    if let Ok(ev) = inspect_task_evidence(db, paths, conv_id) {
        out.push_str(&format!(
            "- Verification Receipts: test={}, build={}, live_run={}, last_terminal_failed={}\n",
            ev.post_edit_test.as_str(),
            ev.post_edit_build.as_str(),
            ev.post_edit_live_run.as_str(),
            ev.last_terminal_failed
        ));
    }

    if let Ok(runs) = db.list_tool_runs(conv_id) {
        let recent = runs.iter().rev().take(30).rev();
        out.push_str(&format!("- Tool Runs (showing up to 30 of {}):\n", runs.len()));
        for r in recent {
            let detail = if r.tool_name == "run_command" {
                extract_cmd(&r.args_json).unwrap_or_else(|| r.tool_summary.clone())
            } else {
                r.tool_summary.clone()
            };
            out.push_str(&format!("  - `[{}]` {} — {}\n", r.status, r.tool_name, detail));
        }
    }

    if let Ok(Some(story)) = read_session_story(paths, conv_id) {
        if !story.trim().is_empty() {
            out.push_str("\n#### Session Story Excerpt\n");
            out.push_str(&truncate_chars(&story, MAX_SESSION_STORY_CHARS));
            out.push('\n');
        }
    }

    out
}

fn accumulate_session_corpus(
    db: &BrainDb,
    paths: &BrainPaths,
    conv_id: &str,
    title: &str,
    updated_at: &str,
    tool_counts: &mut HashMap<String, (usize, usize)>,
    stories_block: &mut String,
) {
    if let Ok(runs) = db.list_tool_runs(conv_id) {
        for r in runs {
            let entry = tool_counts.entry(r.tool_name).or_insert((0, 0));
            entry.0 += 1;
            if r.status == "failed" || r.status == "denied" {
                entry.1 += 1;
            }
        }
    }

    let Ok(Some(story)) = read_session_story(paths, conv_id) else {
        return;
    };
    let trimmed = story.trim();
    if trimmed.is_empty() || stories_block.len() >= MAX_CORPUS_TOTAL_CHARS {
        return;
    }
    stories_block.push_str(&format!(
        "\n##### Session `{title}` ({updated_at})\n{}\n",
        truncate_chars(trimmed, MAX_CORPUS_STORY_EXCERPT)
    ));
}

/// Harvests cross-session corpus evidence across workspaces (stories + aggregated tool telemetry).
pub fn harvest_corpus_evidence(
    db: &BrainDb,
    paths: &BrainPaths,
    ws: &WorkspaceRecord,
) -> String {
    let ws_root = Path::new(&ws.root_path);
    let mut out = String::from("### Harvested Harness Corpus Evidence (Cross-Session)\n");
    out.push_str(&format_existing_inventory(paths, ws_root));

    let Ok(groups) = db.list_all_workspace_conversations(None) else {
        out.push_str("- Unable to enumerate workspace conversations.\n");
        return out;
    };

    let mut sessions_scanned = 0usize;
    let mut tool_counts: HashMap<String, (usize, usize)> = HashMap::new();
    let mut stories_block = String::new();

    for conv in groups.into_iter().flat_map(|g| g.conversations).take(MAX_CORPUS_SESSIONS) {
        sessions_scanned += 1;
        accumulate_session_corpus(
            db,
            paths,
            &conv.id,
            &conv.title,
            &conv.updated_at,
            &mut tool_counts,
            &mut stories_block,
        );
    }

    out.push_str(&format!("- Sessions Scanned: {sessions_scanned}\n"));
    let mut sorted_tools: Vec<_> = tool_counts.into_iter().collect();
    sorted_tools.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
    if !sorted_tools.is_empty() {
        out.push_str("- Top Corpus Tool Telemetry (total / failed-or-denied):\n");
        for (name, (tot, fail)) in sorted_tools.into_iter().take(12) {
            out.push_str(&format!("  - `{name}`: {tot} runs ({fail} failed/denied)\n"));
        }
    }
    if !stories_block.is_empty() {
        out.push_str("\n#### Cross-Session Story Excerpts");
        out.push_str(&stories_block);
    }
    truncate_chars(&out, MAX_CORPUS_TOTAL_CHARS)
}

/// Builds the PlanMode::Locked blueprint nudge encoding the Skill vs. Plugin contract.
pub fn build_distill_nudge(args: &DistillArgs, evidence_md: &str) -> EphemeralNudge {
    let focus_line = args
        .focus
        .as_deref()
        .map(|f| format!("User focus note: \"{f}\"\n"))
        .unwrap_or_default();

    let prompt = format!(
        "DISTILL BLUEPRINT MODE (/distill scope={} target={}):\n\
        You are in read-only `PlanMode::Locked`. Reverse-engineer the harvested evidence below, distill its procedural knowledge and failure scars, and draft a reviewable blueprint artifact via `write_artifact(filename='DISTILL_PLAN.md', artifact_kind='plan', push_to_user=true)`.\n\
        Workspace mutations and shell commands are disabled until the user reviews `DISTILL_PLAN.md` (with optional inline line comments) and clicks **Proceed**.\n\
        {focus_line}\n\
        ### Industry-Standard Skill vs. Plugin Contract (CrustAgent)\n\
        1. **Skill** (`.crustagent/skills/<name>/SKILL.md`): Single, on-demand procedural workflow. Must have YAML frontmatter (`name`, `description`, optional `argument-hint`) + concise falsifiable steps + optional `references/` or `scripts/`. Zero system-prompt cost until invoked.\n\
        2. **Plugin** (`.crustagent/plugins/<name>/`): Versioned, multi-surface suite with `plugin.json` (`name`, `displayName`, `version`, `description`, `suggestedPrompts`), `README.md`, `skills/<name>/SKILL.md`, `rules/*.md` (always-on or `globs`-scoped invariants), and optional `scripts/`.\n\
        3. **Custom User Hooks**: User-owned hooks live in `<workspace>/.crustagent/hooks/<name>.json` (loaded by `load_user_hooks`) or inside an opted-in plugin's `hooks.json`.\n\
        4. **Grounding Rule**: Every command, file seam, and guardrail in `DISTILL_PLAN.md` must trace back to the harvested evidence (or be explicitly flagged as unverified). Prune dead ends, preserve failure scars as explicit guards.\n\n\
        In `DISTILL_PLAN.md`, include: (a) Target (`skill` or `plugin`) & rationale, (b) Exact file tree to create, (c) Distilled procedure / invariant seeds / failure scars, (d) Verification check.\n\n\
        {evidence_md}",
        args.scope.as_str(),
        args.target.as_str()
    );

    EphemeralNudge {
        names: vec!["Distill Blueprint".into()],
        kind: "builtin".into(),
        prompt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_distill_args_supports_any_token_order() {
        let a = parse_distill_args(None);
        assert_eq!(a.scope, DistillScope::Session);
        assert_eq!(a.target, DistillTarget::Auto);
        assert_eq!(a.focus, None);

        let b = parse_distill_args(Some("plugin corpus auth workflow"));
        assert_eq!(b.scope, DistillScope::Corpus);
        assert_eq!(b.target, DistillTarget::Plugin);
        assert_eq!(b.focus.as_deref(), Some("auth workflow"));

        let c = parse_distill_args(Some("--session --skill tauri ipc"));
        assert_eq!(c.scope, DistillScope::Session);
        assert_eq!(c.target, DistillTarget::Skill);
        assert_eq!(c.focus.as_deref(), Some("tauri ipc"));
    }
}
