use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::security::boundary::inspect_git_worktree;
use crate::security::redactor::Redactor;

const MAX_DIFF_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GitDiffFile {
    pub path: String,
    pub old_path: Option<String>,
    pub status: String,
    pub staged: bool,
    pub unstaged: bool,
    pub additions: usize,
    pub deletions: usize,
    pub is_binary: bool,
    pub diff: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WorkspaceGitDiff {
    pub is_git_repo: bool,
    pub branch: Option<String>,
    pub truncated: bool,
    pub total_additions: usize,
    pub total_deletions: usize,
    pub files: Vec<GitDiffFile>,
}

/// Safe read-only Git status + unified diff inspector (`T18`).
/// Always disables `core.fsmonitor`, `diff.external`, `--no-ext-diff`, and `--no-textconv`.
pub fn inspect_workspace_git_diff(
    workspace_root: &Path,
    redactor: &Redactor,
) -> CoreResult<WorkspaceGitDiff> {
    if !workspace_root.is_dir() {
        return Err(CoreError::NotFound(format!(
            "workspace directory '{}' does not exist",
            workspace_root.display()
        )));
    }

    let status_out = base_git_cmd(workspace_root)
        .args(["status", "--porcelain=v1", "-z"])
        .output()
        .map_err(|e| CoreError::Io(format!("failed to invoke git status: {e}")))?;

    if !status_out.status.success() {
        return Ok(WorkspaceGitDiff {
            is_git_repo: false,
            branch: None,
            truncated: false,
            total_additions: 0,
            total_deletions: 0,
            files: Vec::new(),
        });
    }

    let branch = inspect_git_worktree(workspace_root).and_then(|g| g.branch);
    let mut files = parse_porcelain_z(&status_out.stdout);

    let diff_raw = run_safe_unified_diff(workspace_root)?;
    let parsed_diffs = parse_unified_diff(&diff_raw);

    let mut remaining_bytes = MAX_DIFF_BYTES;
    let mut truncated = false;
    let mut total_additions = 0usize;
    let mut total_deletions = 0usize;

    for file in &mut files {
        if let Some(entry) = parsed_diffs.get(&file.path) {
            file.additions = entry.additions;
            file.deletions = entry.deletions;
            file.is_binary = entry.is_binary;
            total_additions += entry.additions;
            total_deletions += entry.deletions;

            let redacted = redactor.redact(&entry.diff);
            if remaining_bytes == 0 {
                if !redacted.is_empty() {
                    truncated = true;
                }
            } else if redacted.len() <= remaining_bytes {
                remaining_bytes -= redacted.len();
                file.diff = redacted;
            } else {
                let mut cut = remaining_bytes;
                while cut > 0 && !redacted.is_char_boundary(cut) {
                    cut -= 1;
                }
                let mut snippet = redacted[..cut].to_string();
                snippet.push_str("\n... [diff truncated at 256 KiB limit]");
                file.diff = snippet;
                remaining_bytes = 0;
                truncated = true;
            }
        }
    }

    Ok(WorkspaceGitDiff {
        is_git_repo: true,
        branch,
        truncated,
        total_additions,
        total_deletions,
        files,
    })
}

fn base_git_cmd(workspace_root: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(workspace_root)
        .args(["-c", "core.fsmonitor=false", "-c", "diff.external="])
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_EXTERNAL_DIFF")
        .env_remove("OPENROUTER_API_KEY");
    cmd
}

fn run_safe_unified_diff(workspace_root: &Path) -> CoreResult<String> {
    let head_diff = base_git_cmd(workspace_root)
        .args([
            "diff",
            "HEAD",
            "--no-ext-diff",
            "--no-textconv",
            "--unified=3",
        ])
        .output()
        .map_err(|e| CoreError::Io(format!("failed to invoke git diff: {e}")))?;

    if head_diff.status.success() {
        return Ok(String::from_utf8_lossy(&head_diff.stdout).into_owned());
    }

    // Fallback for unborn HEAD (freshly initialized repo with staged files only).
    let cached_diff = base_git_cmd(workspace_root)
        .args([
            "diff",
            "--cached",
            "--no-ext-diff",
            "--no-textconv",
            "--unified=3",
        ])
        .output()
        .map_err(|e| CoreError::Io(format!("failed to invoke git diff --cached: {e}")))?;

    Ok(String::from_utf8_lossy(&cached_diff.stdout).into_owned())
}

pub fn parse_porcelain_z(raw: &[u8]) -> Vec<GitDiffFile> {
    let mut out = Vec::new();
    let mut parts = raw.split(|&b| b == 0).peekable();

    while let Some(chunk) = parts.next() {
        if chunk.len() < 4 {
            continue;
        }
        let x = chunk[0] as char;
        let y = chunk[1] as char;
        let path = String::from_utf8_lossy(&chunk[3..]).into_owned();
        let old_path = if matches!(x, 'R' | 'C') || matches!(y, 'R' | 'C') {
            parts.next().map(|p| String::from_utf8_lossy(p).into_owned())
        } else {
            None
        };

        let status = if x == '?' && y == '?' {
            "?"
        } else if x == 'A' || y == 'A' {
            "A"
        } else if x == 'D' || y == 'D' {
            "D"
        } else if x == 'R' || y == 'R' {
            "R"
        } else if x == 'U' || y == 'U' {
            "U"
        } else {
            "M"
        };

        out.push(GitDiffFile {
            path,
            old_path,
            status: status.to_string(),
            staged: x != ' ' && x != '?',
            unstaged: y != ' ' && y != '?',
            additions: 0,
            deletions: 0,
            is_binary: false,
            diff: String::new(),
        });
    }

    out
}

#[derive(Default)]
pub struct ParsedFileDiff {
    pub additions: usize,
    pub deletions: usize,
    pub is_binary: bool,
    pub diff: String,
}

pub fn parse_unified_diff(raw: &str) -> HashMap<String, ParsedFileDiff> {
    let mut map: HashMap<String, ParsedFileDiff> = HashMap::new();
    let mut current_path: Option<String> = None;
    let mut current = ParsedFileDiff::default();
    let mut in_hunk = false;

    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("diff --git ") {
            if let Some(prev_path) = current_path.take() {
                map.insert(prev_path, std::mem::take(&mut current));
            }
            in_hunk = false;
            current_path = extract_b_path_from_header(rest);
            continue;
        }

        if let Some(b_path) = line.strip_prefix("+++ b/") {
            current_path = Some(b_path.to_string());
            continue;
        }
        if line == "+++ /dev/null" {
            continue;
        }
        if line.starts_with("--- ") || line.starts_with("index ") {
            continue;
        }
        if line.starts_with("Binary files ") || line == "GIT binary patch" {
            current.is_binary = true;
            continue;
        }
        if line.starts_with("@@ ") {
            in_hunk = true;
        }
        if in_hunk {
            if line.starts_with('+') && !line.starts_with("+++") {
                current.additions += 1;
            } else if line.starts_with('-') && !line.starts_with("---") {
                current.deletions += 1;
            }
            if !current.diff.is_empty() {
                current.diff.push('\n');
            }
            current.diff.push_str(line);
        }
    }

    if let Some(last_path) = current_path {
        map.insert(last_path, current);
    }

    map
}

fn extract_b_path_from_header(header_rest: &str) -> Option<String> {
    header_rest
        .split(" b/")
        .nth(1)
        .map(|s| s.trim_matches('"').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn non_git_directory_returns_gracefully() {
        let dir = TempDir::new().expect("tempdir");
        let redactor = Redactor::new();
        let res = inspect_workspace_git_diff(dir.path(), &redactor).expect("should not error");
        assert!(!res.is_git_repo);
        assert!(res.branch.is_none());
        assert!(res.files.is_empty());
        assert_eq!(res.total_additions, 0);
        assert_eq!(res.total_deletions, 0);
    }

    #[test]
    fn parses_porcelain_z_and_renames() {
        let raw = b" M src/main.rs\0A  src/new.rs\0R  src/moved.rs\0src/old.rs\0?? notes.txt\0";
        let files = parse_porcelain_z(raw);
        assert_eq!(files.len(), 4);

        assert_eq!(files[0].path, "src/main.rs");
        assert_eq!(files[0].status, "M");
        assert!(!files[0].staged);
        assert!(files[0].unstaged);

        assert_eq!(files[1].path, "src/new.rs");
        assert_eq!(files[1].status, "A");
        assert!(files[1].staged);

        assert_eq!(files[2].path, "src/moved.rs");
        assert_eq!(files[2].old_path.as_deref(), Some("src/old.rs"));
        assert_eq!(files[2].status, "R");

        assert_eq!(files[3].path, "notes.txt");
        assert_eq!(files[3].status, "?");
    }

    #[test]
    fn parses_unified_diff_counts_and_hunks() {
        let sample = "\
diff --git a/src/app.rs b/src/app.rs
index 1111111..2222222 100644
--- a/src/app.rs
+++ b/src/app.rs
@@ -1,3 +1,4 @@
 fn main() {
-    println!(\"old\");
+    println!(\"new\");
+    println!(\"extra\");
 }
";
        let parsed = parse_unified_diff(sample);
        let entry = parsed.get("src/app.rs").expect("src/app.rs diff");
        assert_eq!(entry.additions, 2);
        assert_eq!(entry.deletions, 1);
        assert!(!entry.is_binary);
        assert!(entry.diff.starts_with("@@ -1,3 +1,4 @@"));
        assert!(entry.diff.contains("+    println!(\"extra\");"));
    }

    #[test]
    fn live_git_repo_inspect_and_redact() {
        let dir = TempDir::new().expect("tempdir");
        let run = |args: &[&str]| {
            let out = Command::new("git")
                .current_dir(dir.path())
                .args(args)
                .output()
                .expect("git");
            assert!(out.status.success(), "git {:?} failed", args);
        };
        run(&["init"]);
        run(&["config", "user.email", "test@example.com"]);
        run(&["config", "user.name", "Test"]);
        std::fs::write(dir.path().join("hello.txt"), "line1\n").unwrap();
        run(&["add", "hello.txt"]);
        run(&["commit", "-m", "init"]);

        std::fs::write(
            dir.path().join("hello.txt"),
            "line1\nOPENROUTER_API_KEY=sk-or-v1-secret123456\n",
        )
        .unwrap();
        std::fs::write(dir.path().join("untracked.txt"), "hi\n").unwrap();

        let redactor = Redactor::new();
        let diff = inspect_workspace_git_diff(dir.path(), &redactor).expect("inspect");
        assert!(diff.is_git_repo);
        assert_eq!(diff.total_additions, 1);
        assert_eq!(diff.total_deletions, 0);
        assert_eq!(diff.files.len(), 2);

        let modified = diff.files.iter().find(|f| f.path == "hello.txt").unwrap();
        assert_eq!(modified.status, "M");
        assert!(modified.diff.contains("[REDACTED]"));
        assert!(!modified.diff.contains("sk-or-v1-secret123456"));
    }
}
