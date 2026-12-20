use std::fs;
use std::path::Path;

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
    pub workspace_has_executables: bool,
    pub workspace_has_test_suite: bool,
    pub post_edit_test: EvidenceStatus,
    pub post_edit_build: EvidenceStatus,
    pub post_edit_live_run: EvidenceStatus,
    pub last_terminal_failed: bool,
    pub last_terminal_summary: Option<String>,
}

impl TaskEvidenceSnapshot {
    pub fn needs_post_edit_verification(&self) -> bool {
        if !self.has_code_edits || !self.workspace_has_executables {
            return false;
        }
        if self.last_terminal_failed {
            return true;
        }
        if self.workspace_has_test_suite {
            self.post_edit_test != EvidenceStatus::Passed
                && self.post_edit_build != EvidenceStatus::Passed
        } else {
            self.post_edit_test != EvidenceStatus::Passed
                && self.post_edit_build != EvidenceStatus::Passed
                && self.post_edit_live_run != EvidenceStatus::Passed
        }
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
            "has_executables=\"{}\" has_test_suite=\"{}\" code_edited=\"{}\" post_edit_tests=\"{}\" post_edit_build=\"{}\" post_edit_live_run=\"{}\" prediction_mismatch=\"{}\"",
            self.workspace_has_executables,
            self.workspace_has_test_suite,
            self.has_code_edits,
            self.post_edit_test.as_str(),
            self.post_edit_build.as_str(),
            self.post_edit_live_run.as_str(),
            self.last_terminal_failed,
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
    let task_rec = artifacts.iter().find(|a| a.artifact_kind == ArtifactKind::TaskList);
    let has_walkthrough = artifacts.iter().any(|a| a.artifact_kind == ArtifactKind::Walkthrough);

    let runs = db.list_tool_runs(conv_id)?;
    let last_edit_idx = runs.iter().rposition(|r| {
        r.status == "succeeded"
            && matches!(
                r.tool_name.as_str(),
                "write_to_file" | "replace_file_content" | "multi_replace_file_content"
            )
            && !is_prose_only_edit(&r.args_json)
    });
    if task_rec.is_none() && last_edit_idx.is_none() {
        return Ok(TaskEvidenceSnapshot::default());
    }

    let (ws_exec, ws_tests) = db
        .get_conversation(conv_id)
        .ok()
        .and_then(|c| db.get_workspace(&c.workspace_id).ok())
        .map(|w| scan_workspace_capabilities(Path::new(&w.root_path)))
        .unwrap_or((false, false));

    let mut snap = TaskEvidenceSnapshot {
        has_task_list: task_rec.is_some(),
        has_walkthrough,
        has_code_edits: last_edit_idx.is_some(),
        workspace_has_executables: ws_exec,
        workspace_has_test_suite: ws_tests,
        ..Default::default()
    };

    if let Some(task_rec) = task_rec {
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
    }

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
    [
        "cargo check",
        "cargo clippy",
        "cargo build",
        "npm run build",
        "pnpm build",
        "yarn build",
        "pnpm check",
        "yarn check",
        "tsc",
        "vite build",
        "eslint",
        "ruff",
        "mypy",
        "go build",
        "go vet",
        "make",
    ]
    .iter()
    .any(|p| lower.contains(p))
}

fn is_live_cmd(lower: &str) -> bool {
    ["tauri dev", "npm run dev", "cargo run", "uvicorn", "flask run", "node ", "python "]
        .iter()
        .any(|p| lower.contains(p))
}

fn is_prose_only_edit(args_json: &str) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(args_json) else {
        return false;
    };
    let path = ["path", "TargetFile", "AbsolutePath", "file_path"]
        .iter()
        .find_map(|k| v.get(*k).and_then(Value::as_str))
        .unwrap_or("");
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    matches!(ext.as_str(), "md" | "markdown" | "txt" | "rst" | "adoc")
}

/// Bounded workspace scan (max 400 entries) detecting whether executable/code files
/// and any test suite/runner exist so markdown-only workspaces skip terminal verification.
fn scan_workspace_capabilities(root: &Path) -> (bool, bool) {
    let mut has_exec = false;
    let mut has_tests = false;
    let mut stack = vec![root.to_path_buf()];
    let mut visited = 0usize;

    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            visited += 1;
            if visited > 400 || (has_exec && has_tests) {
                return (has_exec, has_tests);
            }
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if path.is_dir() {
                if matches!(name.as_str(), ".git" | "node_modules" | "target" | ".crustagent" | "dist" | "build") {
                    continue;
                }
                if matches!(name.as_str(), "tests" | "test" | "__tests__" | "spec") {
                    has_tests = true;
                }
                stack.push(path);
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            if matches!(
                ext.as_str(),
                "rs" | "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" | "py" | "go" | "sh" | "bash" | "rb" | "java" | "c" | "cpp"
            ) || matches!(name.as_str(), "cargo.toml" | "package.json" | "pyproject.toml" | "go.mod" | "makefile")
            {
                has_exec = true;
            }
            if name.contains(".test.") || name.contains(".spec.") || name.ends_with("_test.go") || name.ends_with("_test.rs") || (name.starts_with("test_") && ext == "py") || name == "pytest.ini" || name == "vitest.config.ts" {
                has_tests = true;
            }
            #[cfg(unix)]
            if !has_exec {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(meta) = entry.metadata() {
                    if meta.permissions().mode() & 0o111 != 0 {
                        has_exec = true;
                    }
                }
            }
        }
    }
    (has_exec, has_tests)
}
