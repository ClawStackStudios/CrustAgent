use std::fs;

use chrono::Utc;

use crate::brain::history::resolve_effective_user_profile;
use crate::brain::{ensure_real_dir, write_file_0600, BrainPaths};
use crate::error::CoreResult;

#[derive(Debug, Clone)]
pub struct SessionStorySections {
    pub user: String,
    pub goal: String,
    pub trajectory: String,
    pub open_threads: String,
}

pub fn ensure_session_story_initialized(
    paths: &BrainPaths,
    conv_id: &str,
    workspace_name: &str,
    started_at: &str,
) -> CoreResult<String> {
    let dir = paths.conversation_dir(conv_id);
    ensure_real_dir(&dir)?;
    ensure_real_dir(&paths.conversation_scratch_dir(conv_id))?;
    let path = paths.conversation_story_path(conv_id);
    if path.exists() {
        return Ok(fs::read_to_string(&path)?);
    }

    let user_line = resolve_effective_user_profile(paths, conv_id)
        .map(|p| match p.preferred_address {
            Some(addr) => format!("{} (address as \"{}\")", p.user_name, addr),
            None => p.user_name,
        })
        .unwrap_or_else(|| "Unresolved — ask user if needed.".to_string());

    let sections = SessionStorySections {
        user: user_line,
        goal: "Pending session goal.".to_string(),
        trajectory: "_No trajectory entries recorded yet._".to_string(),
        open_threads: "- None recorded yet.".to_string(),
    };
    let rendered = render_session_story(conv_id, workspace_name, started_at, &Utc::now().to_rfc3339(), &sections);
    write_file_0600(&path, rendered.as_bytes())?;
    Ok(rendered)
}

pub fn read_session_story(paths: &BrainPaths, conv_id: &str) -> CoreResult<Option<String>> {
    let path = paths.conversation_story_path(conv_id);
    if !path.exists() {
        return Ok(None);
    }
    Ok(Some(fs::read_to_string(path)?))
}

pub fn append_trajectory_line(
    paths: &BrainPaths,
    conv_id: &str,
    workspace_name: &str,
    started_at: &str,
    line: &str,
) -> CoreResult<String> {
    let existing = ensure_session_story_initialized(paths, conv_id, workspace_name, started_at)?;
    let mut sections = parse_session_story(&existing);
    if sections.trajectory.trim() == "_No trajectory entries recorded yet._" {
        sections.trajectory.clear();
    }
    if !sections.trajectory.is_empty() && !sections.trajectory.ends_with('\n') {
        sections.trajectory.push('\n');
    }
    sections.trajectory.push_str(line.trim_end());
    let rendered = render_session_story(
        conv_id,
        workspace_name,
        started_at,
        &Utc::now().to_rfc3339(),
        &sections,
    );
    write_file_0600(&paths.conversation_story_path(conv_id), rendered.as_bytes())?;
    Ok(rendered)
}

pub fn update_session_story_sections(
    paths: &BrainPaths,
    conv_id: &str,
    workspace_name: &str,
    started_at: &str,
    user: Option<&str>,
    goal: Option<&str>,
    trajectory: Option<&str>,
    open_threads: Option<&str>,
) -> CoreResult<String> {
    let existing = ensure_session_story_initialized(paths, conv_id, workspace_name, started_at)?;
    let mut sections = parse_session_story(&existing);
    if let Some(u) = user.map(str::trim).filter(|s| !s.is_empty()) {
        sections.user = u.to_string();
    }
    if let Some(g) = goal.map(str::trim).filter(|s| !s.is_empty()) {
        sections.goal = g.to_string();
    }
    if let Some(t) = trajectory.map(str::trim).filter(|s| !s.is_empty()) {
        if sections.trajectory.trim() == "_No trajectory entries recorded yet._" {
            sections.trajectory.clear();
        }
        if sections.trajectory.is_empty() {
            sections.trajectory = t.to_string();
        } else if !sections.trajectory.contains(t) {
            if !sections.trajectory.ends_with('\n') {
                sections.trajectory.push('\n');
            }
            sections.trajectory.push_str(t);
        }
    }
    if let Some(o) = open_threads.map(str::trim).filter(|s| !s.is_empty()) {
        sections.open_threads = o.to_string();
    }
    let rendered = render_session_story(
        conv_id,
        workspace_name,
        started_at,
        &Utc::now().to_rfc3339(),
        &sections,
    );
    write_file_0600(&paths.conversation_story_path(conv_id), rendered.as_bytes())?;
    Ok(rendered)
}

pub fn render_session_story(
    conv_id: &str,
    workspace_name: &str,
    started_at: &str,
    updated_at: &str,
    s: &SessionStorySections,
) -> String {
    format!(
        "# Session Story — {conv_id}\n\
         _Started: {started_at} · Updated: {updated_at} · Workspace: {workspace_name}_\n\n\
         ## User\n\
         {}\n\n\
         ## Goal\n\
         {}\n\n\
         ## Trajectory\n\
         {}\n\n\
         ## Open Threads\n\
         {}\n",
        s.user.trim(),
        s.goal.trim(),
        s.trajectory.trim(),
        s.open_threads.trim(),
    )
}

pub fn parse_session_story(raw: &str) -> SessionStorySections {
    let user = extract_section(raw, "## User").unwrap_or_default();
    let goal = extract_section(raw, "## Goal").unwrap_or_default();
    let trajectory = extract_section(raw, "## Trajectory").unwrap_or_default();
    let open_threads = extract_section(raw, "## Open Threads").unwrap_or_default();
    SessionStorySections {
        user,
        goal,
        trajectory,
        open_threads,
    }
}

/// Compact per-turn view of `story.md`: keeps `Goal`, `Open Threads`, and the last 3
/// trajectory beats so `messages[0]` stays bounded while full history remains on disk.
pub fn render_compact_session_orbit(raw: &str) -> String {
    if raw.trim().is_empty() {
        return String::new();
    }
    let s = parse_session_story(raw);
    let beats: Vec<&str> = s
        .trajectory
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with("_No trajectory"))
        .collect();
    let omitted = beats.len().saturating_sub(3);
    let tail = if beats.is_empty() {
        "_No trajectory entries recorded yet._".to_string()
    } else {
        beats[omitted..].join("\n")
    };
    let note = if omitted > 0 {
        format!("\n_({omitted} earlier trajectory beat(s) on disk — call `brain_read_story` for full history.)_")
    } else {
        String::new()
    };
    format!(
        "## Goal\n{}\n\n## Trajectory (Recent){}\n{}\n\n## Open Threads\n{}",
        if s.goal.trim().is_empty() { "_Not set._" } else { s.goal.trim() },
        note,
        tail,
        if s.open_threads.trim().is_empty() { "_None._" } else { s.open_threads.trim() },
    )
}

fn extract_section(raw: &str, heading: &str) -> Option<String> {
    let mut in_section = false;
    let mut lines = Vec::new();
    for line in raw.lines() {
        if line.trim() == heading {
            in_section = true;
            continue;
        }
        if in_section {
            if line.starts_with("## ") {
                break;
            }
            lines.push(line);
        }
    }
    if in_section {
        Some(lines.join("\n").trim().to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn update_session_story_sections_appends_trajectory_without_overwrite() {
        let tmp = TempDir::new().unwrap();
        let paths = BrainPaths::from_root(tmp.path().to_path_buf());
        let conv_id = "conv-append-test";

        let _ = update_session_story_sections(
            &paths,
            conv_id,
            "Demo",
            "2026-12-20T00:00:00Z",
            None,
            Some("First goal"),
            Some("- [2026-12-20] beat 1"),
            None,
        )
        .unwrap();

        let after_second = update_session_story_sections(
            &paths,
            conv_id,
            "Demo",
            "2026-12-20T00:00:00Z",
            None,
            Some("New goal"),
            Some("- [2026-12-20] beat 2"),
            None,
        )
        .unwrap();

        assert!(!after_second.contains("_No trajectory entries recorded yet._"));
        assert!(after_second.contains("## Goal\nNew goal"));
        assert!(after_second.contains("- [2026-12-20] beat 1"));
        assert!(after_second.contains("- [2026-12-20] beat 2"));

        let after_dup = update_session_story_sections(
            &paths,
            conv_id,
            "Demo",
            "2026-12-20T00:00:00Z",
            None,
            None,
            Some("- [2026-12-20] beat 2"),
            None,
        )
        .unwrap();
        assert_eq!(after_dup.matches("- [2026-12-20] beat 2").count(), 1);
    }

    #[test]
    fn render_compact_session_orbit_keeps_last_three_beats() {
        let raw = "# Session Story\n## User\nLucas\n## Goal\nShip Phase 1 cleanly.\n## Trajectory\n- beat 1\n- beat 2\n- beat 3\n- beat 4\n- beat 5\n## Open Threads\n- Verify cargo tests\n";
        let compact = render_compact_session_orbit(raw);
        assert!(compact.contains("Ship Phase 1 cleanly.") && compact.contains("Verify cargo tests"));
        assert!(!compact.contains("- beat 1") && !compact.contains("- beat 2"));
        assert!(compact.contains("- beat 3") && compact.contains("- beat 4") && compact.contains("- beat 5"));
        assert!(compact.contains("2 earlier trajectory beat(s) on disk"));
    }
}
