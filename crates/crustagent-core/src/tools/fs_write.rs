use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::tools::fs_read::is_likely_binary;

const MAX_WRITE_BYTES: usize = 5 * 1024 * 1024;

struct TempFileGuard(Option<PathBuf>);

impl Drop for TempFileGuard {
    fn drop(&mut self) {
        if let Some(p) = self.0.take() {
            let _ = fs::remove_file(p);
        }
    }
}

/// Atomic same-directory temp-file + `sync_data` + `rename` preserving existing permissions.
pub fn atomic_write_file(canonical_path: &Path, bytes: &[u8]) -> CoreResult<()> {
    let parent = canonical_path.parent().ok_or_else(|| {
        CoreError::Validation(format!(
            "cannot determine parent directory for '{}'",
            canonical_path.display()
        ))
    })?;
    fs::create_dir_all(parent)?;

    let existing_perms = fs::symlink_metadata(canonical_path)
        .ok()
        .filter(|m| m.is_file())
        .map(|m| m.permissions());

    let tmp_path = parent.join(format!(".crustagent.tmp.{}", Uuid::new_v4().simple()));
    let mut guard = TempFileGuard(Some(tmp_path.clone()));

    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NOFOLLOW);
    }

    let mut file = opts.open(&tmp_path)?;
    file.write_all(bytes)?;
    file.sync_data()?;
    drop(file);

    if let Some(perms) = existing_perms {
        let _ = fs::set_permissions(&tmp_path, perms);
    }

    fs::rename(&tmp_path, canonical_path)?;
    guard.0 = None;
    Ok(())
}

pub fn exec_write_to_file(
    canonical_path: &Path,
    content: &str,
    overwrite: bool,
) -> CoreResult<Value> {
    if content.len() > MAX_WRITE_BYTES {
        return Err(CoreError::Validation(format!(
            "content size ({} bytes) exceeds 5 MiB limit",
            content.len()
        )));
    }
    if canonical_path.exists() && !overwrite {
        return Err(CoreError::Validation(format!(
            "file '{}' already exists and overwrite=false",
            canonical_path.display()
        )));
    }
    atomic_write_file(canonical_path, content.as_bytes())?;
    Ok(json!({
        "path": canonical_path.display().to_string(),
        "bytes_written": content.len()
    }))
}

pub fn exec_replace_file_content(
    canonical_path: &Path,
    start_line: usize,
    end_line: usize,
    target_content: &str,
    replacement_content: &str,
    allow_multiple: bool,
) -> CoreResult<Value> {
    let meta = fs::symlink_metadata(canonical_path)?;
    if !meta.is_file() {
        return Err(CoreError::Validation(format!(
            "'{}' is not a regular file",
            canonical_path.display()
        )));
    }
    if is_likely_binary(canonical_path)? {
        return Err(CoreError::Validation(
            "cannot run replace_file_content on binary file".into(),
        ));
    }

    let raw = fs::read_to_string(canonical_path)?;
    let uses_crlf = raw.contains("\r\n");
    let eol = if uses_crlf { "\r\n" } else { "\n" };

    // Split preserving exact per-line byte spans in the normalized LF view
    let normalized = raw.replace("\r\n", "\n");
    let has_trailing_nl = normalized.ends_with('\n');
    let lines: Vec<&str> = normalized.lines().collect();
    let total_lines = lines.len();

    if start_line == 0 || end_line < start_line || end_line > total_lines {
        return Err(CoreError::Validation(format!(
            "line range {start_line}..={end_line} is out of bounds (file has {total_lines} lines)"
        )));
    }

    let target_norm = target_content.replace("\r\n", "\n");
    let replacement_norm = replacement_content.replace("\r\n", "\n");

    let slice = lines[start_line - 1..end_line].join("\n");
    let match_count = slice.matches(&target_norm).count();
    if match_count == 0 {
        return Err(CoreError::Validation(format!(
            "target_content not found within lines {start_line}..={end_line}. Actual slice:\n{slice}"
        )));
    }
    if match_count > 1 && !allow_multiple {
        return Err(CoreError::Validation(format!(
            "target_content matched {match_count} times within lines {start_line}..={end_line} and allow_multiple=false"
        )));
    }

    let replaced_slice = slice.replace(&target_norm, &replacement_norm);
    let mut rebuilt_parts: Vec<String> = Vec::new();
    if start_line > 1 {
        rebuilt_parts.push(lines[..start_line - 1].join("\n"));
    }
    rebuilt_parts.push(replaced_slice.clone());
    if end_line < total_lines {
        rebuilt_parts.push(lines[end_line..].join("\n"));
    }
    let mut final_lf = rebuilt_parts.join("\n");
    if has_trailing_nl && !final_lf.ends_with('\n') {
        final_lf.push('\n');
    }

    let final_bytes = if uses_crlf {
        final_lf.replace('\n', eol)
    } else {
        final_lf
    };

    atomic_write_file(canonical_path, final_bytes.as_bytes())?;

    Ok(json!({
        "path": canonical_path.display().to_string(),
        "replacements": match_count,
        "line_ending": if uses_crlf { "CRLF" } else { "LF" },
        "before_preview": slice,
        "after_preview": replaced_slice
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn replace_preserves_crlf_and_rejects_ambiguous_or_missing_targets() {
        let tmp = TempDir::new().unwrap();
        let file = tmp.path().join("demo.txt");
        fs::write(&file, "line1\r\nfoo\r\nfoo\r\nline4\r\n").unwrap();

        // Ambiguous without allow_multiple
        assert!(exec_replace_file_content(&file, 1, 4, "foo", "bar", false).is_err());

        // Single line range succeeds and preserves CRLF
        exec_replace_file_content(&file, 2, 2, "foo", "bar", false).unwrap();
        let after = fs::read_to_string(&file).unwrap();
        assert_eq!(after, "line1\r\nbar\r\nfoo\r\nline4\r\n");

        // Missing target returns error without modifying file
        assert!(exec_replace_file_content(&file, 1, 4, "missing", "x", false).is_err());
    }
}
