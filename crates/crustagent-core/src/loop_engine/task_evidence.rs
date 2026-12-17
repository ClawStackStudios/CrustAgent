use std::fs;

use serde_json::Value;

use crate::brain::db::BrainDb;
use crate::brain::types::ArtifactKind;
use crate::brain::BrainPaths;
use crate::error::CoreResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EvidenceStatus {
    #[default]
    None,
    Passed,
    Failed,
}

impl EvidenceStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Passed => "passed",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct TaskEvidenceSnapshot {
    pub has_task_list: bool,
    pub total: usize,
    pub done: usize,
    pub in_progress: Option<String>,
    pub remaining: Vec<String>,
    pub has_walkthrough: bool,
    pub walkthrough_after_last_edit: bool,
    pub has_code_edits: bool,
    pub post_edit_test: EvidenceStatus,
    pub post_edit_build: EvidenceStatus,
    pub post_edit_live_run: EvidenceStatus,
    pub last_terminal_failed: bool,
    pub last_terminal_summary: Option<String>,
}

impl TaskEvidenceSnapshot {
    pub fn needs_post_edit_verification(&self) -> bool {
        if !self.has_task_list || !self.has_code_edits {
            return false;
        }
        self.last_terminal_failed
            || (self.post_edit_test != EvidenceStatus::Passed
                && self.post_edit_build != EvidenceStatus::Passed)
    }

    pub fn format_context_tail(&self) -> Option<String> {
        if !self.has_task_list {
            return None;
        }
        let mut out = format!(
            "<ACTIVE_TASK_LIST progress=\"{}/{}\" walkthrough_written=\"{}\">\n",
            self.done, self.total, self.has_walkthrough
        );
        if let Some(ref cur) = self.in_progress {
            out.push_str(&format!("In progress: [/] {cur}\n"));
        }
        for item in self.remaining.iter().take(10) {
            out.push_str(&format!("- [ ] {item}\n"));
        }
        if self.remaining.len() > 10 {
            out.push_str(&format!("... (+{} more unchecked items)\n", self.remaining.len() - 10));
        }
        out.push_str("</ACTIVE_TASK_LIST>\n<VERIFICATION_EVIDENCE ");
        out.push_str(&format!(
            "code_edited=\"{}\" post_edit_tests=\"{}\" post_edit_build=\"{}\" post_edit_live_run=\"{}\"",
            self.has_code_edits,
            self.post_edit_test.as_str(),
            self.post_edit_build.as_str(),
            self.post_edit_live_run.as_str(),
        ));
        if let Some(ref last) = self.last_terminal_summary {
            out.push_str(&format!(" last_terminal=\"{last}\""));
        }
        out.push_str(" />");
        Some(out)
    }
}

pub fn inspect_task_evidence(
    db: &BrainDb,
    paths: &BrainPaths,
    conv_id: &str,
) -> CoreResult<TaskEvidenceSnapshot> {
    let artifacts = db.list_artifacts(conv_id)?;
    let Some(task_rec) = artifacts.iter().find(|a| a.artifact_kind == ArtifactKind::TaskList) else {
        return Ok(TaskEvidenceSnapshot::default());
    };
    let has_walkthrough = artifacts.iter().any(|a| a.artifact_kind == ArtifactKind::Walkthrough);

    let mut snap = TaskEvidenceSnapshot {
        has_task_list: true,
        has_walkthrough,
        ..Default::default()
    };

    let task_path = paths.conversation_artifacts_dir(conv_id).join(&task_rec.filename);
    if let Ok(md) = fs::read_to_string(task_path) {
        for line in md.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("- [x] ").or_else(|| trimmed.strip_prefix("- [X] ")) {
                if !rest.trim().is_empty() {
                    snap.total += 1;
                    snap.done += 1;
                }
            } else if let Some(rest) = trimmed.strip_prefix("- [/] ") {
                snap.total += 1;
                if snap.in_progress.is_none() {
                    snap.in_progress = Some(rest.trim().to_string());
                }
            } else if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
                snap.total += 1;
                snap.remaining.push(rest.trim().to_string());
            }
        }
    }

    let runs = db.list_tool_runs(conv_id)?;
    let last_edit_idx = runs
        .iter()
        .rposition(|r| r.status == "succeeded" && matches!(r.tool_name.as_str(), "write_to_file" | "replace_file_content"));
    snap.has_code_edits = last_edit_idx.is_some();

    let last_walkthrough_idx = runs.iter().rposition(|r| {
        r.status == "succeeded"
            && r.tool_name == "write_artifact"
            && (r.args_json.contains("walkthrough") || r.result_json.as_deref().unwrap_or("").contains("walkthrough"))
    });
    snap.walkthrough_after_last_edit = match (last_walkthrough_idx, last_edit_idx) {
        (Some(w), Some(e)) => w > e,
        (Some(_), None) => true,
        (None, _) => false,
    };

    let post_start = last_edit_idx.map(|i| i + 1).unwrap_or(0);
    for run in &runs[post_start..] {
        if run.tool_name != "run_command" {
            continue;
        }
        let cmd = serde_json::from_str::<Value>(&run.args_json)
            .ok()
            .and_then(|v| v.get("command").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_default();
        let res = run
            .result_json
            .as_deref()
            .and_then(|s| serde_json::from_str::<Value>(s).ok());
        let exit_code = res.as_ref().and_then(|v| v.get("exit_code").and_then(Value::as_i64));
        let passed = run.status == "succeeded" && exit_code == Some(0);
        let status = if passed { EvidenceStatus::Passed } else { EvidenceStatus::Failed };

        snap.last_terminal_failed = !passed;
        snap.last_terminal_summary = Some(format!(
            "{} -> exit {}",
            cmd.chars().take(60).collect::<String>().replace('"', "'"),
            exit_code.map(|c| c.to_string()).unwrap_or_else(|| run.status.clone())
        ));

        let lower = cmd.to_ascii_lowercase();
        if is_test_cmd(&lower) {
            snap.post_edit_test = status;
        }
        if is_build_cmd(&lower) {
            snap.post_edit_build = status;
        }
        if is_live_cmd(&lower) {
            snap.post_edit_live_run = status;
        }
    }

    Ok(snap)
}

fn is_test_cmd(lower: &str) -> bool {
    ["cargo test", "npm test", "npm run test", "pnpm test", "yarn test", "vitest", "jest", "pytest", "go test"]
        .iter()
        .any(|p| lower.contains(p))
}

fn is_build_cmd(lower: &str) -> bool {
    ["cargo check", "cargo build", "npm run build", "tsc", "vite build", "go build", "make"]
        .iter()
        .any(|p| lower.contains(p))
}

fn is_live_cmd(lower: &str) -> bool {
    ["tauri dev", "npm run dev", "cargo run", "uvicorn", "flask run", "node ", "python "]
        .iter()
        .any(|p| lower.contains(p))
}
