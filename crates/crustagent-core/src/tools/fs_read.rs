use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

use ignore::WalkBuilder;
use regex::RegexBuilder;
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

use crate::error::{CoreError, CoreResult};

const MAX_VIEW_LINES: usize = 500;
const MAX_VIEW_BYTES: usize = 40 * 1024;
const BINARY_PROBE_BYTES: usize = 8192;
const MAX_GREP_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_GREP_BYTES: usize = 40 * 1024;
const MAX_WALK_ENTRIES: usize = 50_000;

fn open_nofollow(path: &Path) -> CoreResult<File> {
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NOFOLLOW);
    }
    Ok(opts.open(path)?)
}

pub fn is_likely_binary(path: &Path) -> CoreResult<bool> {
    let mut file = open_nofollow(path)?;
    let mut buf = [0u8; BINARY_PROBE_BYTES];
    let n = file.read(&mut buf)?;
    let sample = &buf[..n];
    if sample.contains(&0) {
        return Ok(true);
    }
    match std::str::from_utf8(sample) {
        Ok(_) => Ok(false),
        Err(e) => {
            // Valid UTF-8 truncated mid-character at end of probe window is NOT binary
            Ok(e.error_len().is_some())
        }
    }
}

pub fn exec_view_file(
    canonical: &Path,
    start_line: Option<usize>,
    end_line: Option<usize>,
) -> CoreResult<Value> {
    let start = start_line.unwrap_or(1);
    if start == 0 {
        return Err(CoreError::Validation(
            "start_line is 1-indexed and must be >= 1".into(),
        ));
    }
    if let Some(end) = end_line {
        if end < start {
            return Err(CoreError::Validation(
                "end_line must be >= start_line".into(),
            ));
        }
    }

    let meta = fs::symlink_metadata(canonical)?;
    if !meta.is_file() {
        return Err(CoreError::Validation(format!(
            "'{}' is not a regular file",
            canonical.display()
        )));
    }
    if is_likely_binary(canonical)? {
        return Ok(json!({
            "path": canonical.display().to_string(),
            "binary": true,
            "size_bytes": meta.len(),
            "message": "Binary or non-UTF-8 file omitted"
        }));
    }

    let file = open_nofollow(canonical)?;
    let mut reader = BufReader::new(file);
    let max_end = end_line
        .map(|e| e.min(start.saturating_add(MAX_VIEW_LINES - 1)))
        .unwrap_or_else(|| start.saturating_add(MAX_VIEW_LINES - 1));

    let mut line_no = 0usize;
    let mut out = String::new();
    let mut bytes_used = 0usize;
    let mut truncated = false;
    let mut shown_start: Option<usize> = None;
    let mut shown_end: Option<usize> = None;

    loop {
        line_no += 1;
        let remaining = MAX_VIEW_BYTES.saturating_sub(bytes_used);
        if line_no > max_end {
            // Check if more lines remain
            let mut probe = [0u8; 1];
            if reader.read(&mut probe)? > 0 {
                truncated = true;
            }
            break;
        }

        let mut raw_line = Vec::new();
        let cap = if line_no >= start {
            (remaining + 1) as u64
        } else {
            // Skip lines before start_line safely with bounded chunks
            1024 * 1024
        };
        let n = reader.by_ref().take(cap).read_until(b'\n', &mut raw_line)?;
        if n == 0 {
            break;
        }

        if line_no < start {
            // Drain rest of an abnormally long skipped line if needed
            while !raw_line.ends_with(b"\n") {
                raw_line.clear();
                let more = reader.by_ref().take(1024 * 1024).read_until(b'\n', &mut raw_line)?;
                if more == 0 {
                    break;
                }
            }
            continue;
        }

        if raw_line.len() > remaining {
            raw_line.truncate(remaining);
            truncated = true;
        }
        let text = String::from_utf8_lossy(&raw_line);
        let trimmed = text.trim_end_matches(['\r', '\n']);
        let formatted = format!("{line_no}: {trimmed}\n");
        bytes_used += formatted.len();
        out.push_str(&formatted);
        if shown_start.is_none() {
            shown_start = Some(line_no);
        }
        shown_end = Some(line_no);

        if bytes_used >= MAX_VIEW_BYTES {
            truncated = true;
            break;
        }
    }

    Ok(json!({
        "path": canonical.display().to_string(),
        "start_line": shown_start.unwrap_or(start),
        "end_line": shown_end.unwrap_or(start),
        "truncated": truncated,
        "content": out
    }))
}

pub fn exec_list_dir(canonical: &Path, limit: Option<usize>) -> CoreResult<Value> {
    let cap = limit.unwrap_or(200).clamp(1, 500);
    let mut entries = Vec::new();
    for entry in fs::read_dir(canonical)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let meta = fs::symlink_metadata(entry.path())?;
        let kind = if meta.file_type().is_symlink() {
            "symlink"
        } else if meta.is_dir() {
            "dir"
        } else if meta.is_file() {
            "file"
        } else {
            "other"
        };
        entries.push((kind != "dir", name, kind, meta.len()));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let truncated = entries.len() > cap;
    entries.truncate(cap);

    let items: Vec<Value> = entries
        .into_iter()
        .map(|(_, name, kind, size_bytes)| json!({ "name": name, "kind": kind, "size_bytes": size_bytes }))
        .collect();

    Ok(json!({
        "path": canonical.display().to_string(),
        "entries": items,
        "truncated": truncated
    }))
}

pub fn exec_find_files(
    canonical_dir: &Path,
    pattern: &str,
    limit: Option<usize>,
    cancel: CancellationToken,
) -> CoreResult<Value> {
    let cap = limit.unwrap_or(100).clamp(1, 500);
    let needle = pattern.trim().to_ascii_lowercase();
    let mut matches = Vec::new();
    let mut visited = 0usize;
    let mut truncated = false;

    let walker = WalkBuilder::new(canonical_dir)
        .follow_links(false)
        .hidden(false)
        .filter_entry(|e| e.file_name() != ".git")
        .build();

    for entry in walker.flatten() {
        if cancel.is_cancelled() {
            return Err(CoreError::Cancelled);
        }
        visited += 1;
        if visited > MAX_WALK_ENTRIES {
            truncated = true;
            break;
        }
        let path = entry.path();
        if path == canonical_dir {
            continue;
        }
        let rel = path
            .strip_prefix(canonical_dir)
            .unwrap_or(path)
            .to_string_lossy();
        let matched = if needle.is_empty() || needle == "*" {
            true
        } else if needle.contains('*') {
            glob_match(&needle, &rel.to_ascii_lowercase())
        } else {
            rel.to_ascii_lowercase().contains(&needle)
        };
        if matched {
            if matches.len() >= cap {
                truncated = true;
                break;
            }
            matches.push(rel.into_owned());
        }
    }

    Ok(json!({
        "root": canonical_dir.display().to_string(),
        "matches": matches,
        "truncated": truncated
    }))
}

pub fn exec_grep_search(
    canonical_dir: &Path,
    query: &str,
    is_regex: bool,
    limit: Option<usize>,
    cancel: CancellationToken,
) -> CoreResult<Value> {
    if query.is_empty() {
        return Err(CoreError::Validation("grep query cannot be empty".into()));
    }
    let cap = limit.unwrap_or(100).clamp(1, 300);
    let pat = if is_regex {
        query.to_string()
    } else {
        regex::escape(query)
    };
    let re = RegexBuilder::new(&pat)
        .size_limit(10 * 1024 * 1024)
        .build()
        .map_err(|e| CoreError::Validation(format!("invalid search pattern: {e}")))?;

    let mut matches = Vec::new();
    let mut bytes_total = 0usize;
    let mut visited = 0usize;
    let mut truncated = false;

    let walker = WalkBuilder::new(canonical_dir)
        .follow_links(false)
        .hidden(false)
        .filter_entry(|e| e.file_name() != ".git")
        .build();

    'walk: for entry in walker.flatten() {
        if cancel.is_cancelled() {
            return Err(CoreError::Cancelled);
        }
        visited += 1;
        if visited > MAX_WALK_ENTRIES {
            truncated = true;
            break;
        }
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(path) else {
            continue;
        };
        if !meta.is_file() || meta.len() > MAX_GREP_FILE_BYTES {
            continue;
        }
        if is_likely_binary(path).unwrap_or(true) {
            continue;
        }
        let Ok(file) = open_nofollow(path) else {
            continue;
        };
        let rel = path
            .strip_prefix(canonical_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned();
        let reader = BufReader::new(file);
        for (idx, line_res) in reader.lines().enumerate() {
            let Ok(line) = line_res else {
                break;
            };
            if re.is_match(&line) {
                let preview: String = line.chars().take(400).collect();
                bytes_total += rel.len() + preview.len() + 24;
                if matches.len() >= cap || bytes_total > MAX_GREP_BYTES {
                    truncated = true;
                    break 'walk;
                }
                matches.push(json!({
                    "file": rel,
                    "line": idx + 1,
                    "preview": preview
                }));
            }
        }
    }

    Ok(json!({
        "root": canonical_dir.display().to_string(),
        "matches": matches,
        "truncated": truncated
    }))
}

fn glob_match(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return text == pattern;
    }
    let mut pos = 0usize;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if i == 0 && !text.starts_with(part) {
            return false;
        }
        if i == parts.len() - 1 && !text[pos..].ends_with(part) {
            return false;
        }
        if let Some(found) = text[pos..].find(part) {
            pos += found + part.len();
        } else {
            return false;
        }
    }
    true
}
