use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::brain::{ensure_real_dir, write_file_0600, BrainPaths};
use crate::error::CoreResult;
use crate::security::redactor::Redactor;
use crate::tools::git_diff::GitDiffFile;

const MAX_DIFF_SOURCE_BYTES: usize = 512 * 1024;
const MAX_LCS_LINES: usize = 1200;

#[derive(Debug, Serialize, Deserialize, Default)]
struct AgentEditsStore {
    files: Vec<GitDiffFile>,
}

fn store_path(paths: &BrainPaths, conversation_id: &str) -> std::path::PathBuf {
    paths.conversation_dir(conversation_id).join("agent_edits.json")
}

/// Reads the persisted latest-only session agent edits (`Vec<GitDiffFile>`).
pub fn list_agent_edits(paths: &BrainPaths, conversation_id: &str) -> CoreResult<Vec<GitDiffFile>> {
    let path = store_path(paths, conversation_id);
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path)?;
    let parsed: AgentEditsStore = serde_json::from_str(&raw).unwrap_or_default();
    Ok(parsed.files)
}

/// Records the latest diff for a file modified by the agent in this conversation (no history).
pub fn record_agent_edit(
    paths: &BrainPaths,
    conversation_id: &str,
    workspace_root: &Path,
    canonical_path: &Path,
    before: Option<&str>,
    after: Option<&str>,
    redactor: &Redactor,
) -> CoreResult<GitDiffFile> {
    let rel = canonical_path
        .strip_prefix(workspace_root)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| canonical_path.to_string_lossy().replace('\\', "/"));

    let status = if before.is_none() { "A" } else { "M" }.to_string();
    let (diff_raw, additions, deletions) =
        build_unified_diff(&rel, before.unwrap_or(""), after.unwrap_or(""));
    let diff = redactor.redact(&diff_raw);

    let entry = GitDiffFile {
        path: rel.clone(),
        old_path: None,
        status,
        staged: false,
        unstaged: true,
        additions,
        deletions,
        is_binary: false,
        diff,
    };

    let dir = paths.conversation_dir(conversation_id);
    ensure_real_dir(&dir)?;
    let mut store = list_agent_edits(paths, conversation_id).unwrap_or_default();
    store.retain(|f| f.path != rel);
    store.insert(0, entry.clone());

    let json = serde_json::to_vec_pretty(&AgentEditsStore { files: store })?;
    write_file_0600(&store_path(paths, conversation_id), &json)?;
    Ok(entry)
}

pub fn read_text_snapshot(path: &Path) -> Option<String> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_DIFF_SOURCE_BYTES as u64 {
        return None;
    }
    fs::read_to_string(path).ok()
}

fn build_unified_diff(rel_path: &str, before: &str, after: &str) -> (String, usize, usize) {
    let old_lines: Vec<&str> = before.lines().collect();
    let new_lines: Vec<&str> = after.lines().collect();

    if old_lines.len() > MAX_LCS_LINES || new_lines.len() > MAX_LCS_LINES {
        let adds = new_lines.len().saturating_sub(old_lines.len());
        let dels = old_lines.len().saturating_sub(new_lines.len());
        let summary = format!(
            "--- a/{rel_path}\n+++ b/{rel_path}\n@@ -1,{} +1,{} @@\n (diff omitted: file exceeds {MAX_LCS_LINES} lines)\n",
            old_lines.len(),
            new_lines.len()
        );
        return (summary, adds, dels);
    }

    let ops = lcs_diff(&old_lines, &new_lines);
    let mut additions = 0usize;
    let mut deletions = 0usize;
    for op in &ops {
        match op {
            DiffOp::Add(_) => additions += 1,
            DiffOp::Del(_) => deletions += 1,
            DiffOp::Eq(_) => {}
        }
    }

    if additions == 0 && deletions == 0 {
        return (String::new(), 0, 0);
    }

    let mut out = format!("--- a/{rel_path}\n+++ b/{rel_path}\n");
    let ctx = 3usize;
    let mut i = 0usize;
    while i < ops.len() {
        if matches!(ops[i], DiffOp::Eq(_)) {
            i += 1;
            continue;
        }
        let start = i.saturating_sub(ctx);
        let mut end = i;
        while end < ops.len() {
            if !matches!(ops[end], DiffOp::Eq(_)) {
                end += 1;
                continue;
            }
            let next_change = (end..ops.len()).find(|&k| !matches!(ops[k], DiffOp::Eq(_)));
            match next_change {
                Some(nc) if nc - end <= ctx * 2 => end = nc,
                _ => {
                    end = (end + ctx).min(ops.len());
                    break;
                }
            }
        }

        let (mut old_pos, mut new_pos) = (1usize, 1usize);
        for op in &ops[..start] {
            match op {
                DiffOp::Eq(_) => {
                    old_pos += 1;
                    new_pos += 1;
                }
                DiffOp::Del(_) => old_pos += 1,
                DiffOp::Add(_) => new_pos += 1,
            }
        }
        let (mut old_cnt, mut new_cnt) = (0usize, 0usize);
        for op in &ops[start..end] {
            match op {
                DiffOp::Eq(_) => {
                    old_cnt += 1;
                    new_cnt += 1;
                }
                DiffOp::Del(_) => old_cnt += 1,
                DiffOp::Add(_) => new_cnt += 1,
            }
        }
        out.push_str(&format!("@@ -{old_pos},{old_cnt} +{new_pos},{new_cnt} @@\n"));
        for op in &ops[start..end] {
            match op {
                DiffOp::Eq(l) => {
                    out.push(' ');
                    out.push_str(l);
                    out.push('\n');
                }
                DiffOp::Del(l) => {
                    out.push('-');
                    out.push_str(l);
                    out.push('\n');
                }
                DiffOp::Add(l) => {
                    out.push('+');
                    out.push_str(l);
                    out.push('\n');
                }
            }
        }
        i = end;
    }
    (out, additions, deletions)
}

#[derive(Clone, Copy)]
enum DiffOp<'a> {
    Eq(&'a str),
    Del(&'a str),
    Add(&'a str),
}

fn lcs_diff<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<DiffOp<'a>> {
    let (n, m) = (old.len(), new.len());
    let mut dp = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if old[i] == new[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let mut ops = Vec::with_capacity(n + m);
    let (mut i, mut j) = (0, 0);
    while i < n && j < m {
        if old[i] == new[j] {
            ops.push(DiffOp::Eq(old[i]));
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            ops.push(DiffOp::Del(old[i]));
            i += 1;
        } else {
            ops.push(DiffOp::Add(new[j]));
            j += 1;
        }
    }
    while i < n {
        ops.push(DiffOp::Del(old[i]));
        i += 1;
    }
    while j < m {
        ops.push(DiffOp::Add(new[j]));
        j += 1;
    }
    ops
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn records_latest_diff_only_and_redacts_secrets() {
        let tmp = TempDir::new().unwrap();
        let paths = BrainPaths::from_root(tmp.path().join("brain"));
        let ws = tmp.path().join("ws");
        let file = ws.join("src/app.rs");
        let redactor = Redactor::new();
        redactor.set_active_secret(Some("sk-or-v1-secret987654"));

        let first = record_agent_edit(
            &paths,
            "conv-1",
            &ws,
            &file,
            None,
            Some("fn main() {\n    println!(\"hi\");\n}\n"),
            &redactor,
        )
        .unwrap();
        assert_eq!(first.status, "A");
        assert_eq!(first.additions, 3);

        let second = record_agent_edit(
            &paths,
            "conv-1",
            &ws,
            &file,
            Some("fn main() {\n    println!(\"hi\");\n}\n"),
            Some("fn main() {\n    let key = \"sk-or-v1-secret987654\";\n}\n"),
            &redactor,
        )
        .unwrap();
        assert_eq!(second.status, "M");
        assert!(!second.diff.contains("secret987654"));

        let listed = list_agent_edits(&paths, "conv-1").unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].path, "src/app.rs");
        assert_eq!(listed[0].status, "M");
    }
}
