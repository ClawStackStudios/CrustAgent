use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::error::{CoreError, CoreResult};
use crate::tools::fs_read::is_likely_binary;
use crate::tools::fs_write::atomic_write_file;

const MAX_CHUNKS: usize = 50;

#[derive(Debug, Clone)]
pub struct ReplaceChunk {
    pub start_line: usize,
    pub end_line: usize,
    pub target_content: String,
    pub replacement_content: String,
    pub allow_multiple: bool,
}

/// Parse `chunks` array from tool call JSON arguments.
pub fn parse_replace_chunks(args: &Value) -> CoreResult<Vec<ReplaceChunk>> {
    let arr = args
        .get("chunks")
        .and_then(Value::as_array)
        .ok_or_else(|| CoreError::Validation("missing required 'chunks' array".into()))?;
    if arr.is_empty() {
        return Err(CoreError::Validation("'chunks' array must not be empty".into()));
    }
    if arr.len() > MAX_CHUNKS {
        return Err(CoreError::Validation(format!(
            "'chunks' exceeds maximum of {MAX_CHUNKS} entries"
        )));
    }

    let mut chunks = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let start_line = req_chunk_usize(item, "start_line", idx)?;
        let end_line = req_chunk_usize(item, "end_line", idx)?;
        let target_content = req_chunk_str(item, "target_content", idx)?.to_string();
        let replacement_content = req_chunk_str(item, "replacement_content", idx)?.to_string();
        let allow_multiple = item
            .get("allow_multiple")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        chunks.push(ReplaceChunk {
            start_line,
            end_line,
            target_content,
            replacement_content,
            allow_multiple,
        });
    }
    Ok(chunks)
}

/// Atomically apply multiple non-overlapping line-range replacements (all-or-nothing).
/// Validates every chunk before mutating disk, then applies bottom-to-top to keep line numbers stable.
pub fn exec_multi_replace_file_content(
    canonical_path: &Path,
    chunks: &[ReplaceChunk],
) -> CoreResult<Value> {
    if chunks.is_empty() {
        return Err(CoreError::Validation("'chunks' must not be empty".into()));
    }
    if chunks.len() > MAX_CHUNKS {
        return Err(CoreError::Validation(format!(
            "'chunks' exceeds maximum of {MAX_CHUNKS} entries"
        )));
    }
    let meta = fs::symlink_metadata(canonical_path)?;
    if !meta.is_file() {
        return Err(CoreError::Validation(format!(
            "'{}' is not a regular file",
            canonical_path.display()
        )));
    }
    if is_likely_binary(canonical_path)? {
        return Err(CoreError::Validation(
            "cannot run multi_replace_file_content on binary file".into(),
        ));
    }

    let raw = fs::read_to_string(canonical_path)?;
    let uses_crlf = raw.contains("\r\n");
    let normalized = raw.replace("\r\n", "\n");
    let has_trailing_nl = normalized.ends_with('\n');
    let lines: Vec<String> = normalized.lines().map(str::to_string).collect();

    let order = validate_and_sort_chunks(&lines, chunks)?;
    let (working, total_replacements) = apply_chunks_bottom_to_top(lines, chunks, &order);

    let mut final_lf = working.join("\n");
    if has_trailing_nl && !final_lf.ends_with('\n') && !working.is_empty() {
        final_lf.push('\n');
    }
    let final_bytes = if uses_crlf {
        final_lf.replace('\n', "\r\n")
    } else {
        final_lf
    };

    atomic_write_file(canonical_path, final_bytes.as_bytes())?;

    Ok(json!({
        "path": canonical_path.display().to_string(),
        "chunks_applied": chunks.len(),
        "total_replacements": total_replacements,
        "line_ending": if uses_crlf { "CRLF" } else { "LF" }
    }))
}

fn validate_and_sort_chunks(lines: &[String], chunks: &[ReplaceChunk]) -> CoreResult<Vec<usize>> {
    let total_lines = lines.len();
    let mut order: Vec<usize> = (0..chunks.len()).collect();
    order.sort_by_key(|&i| (chunks[i].start_line, chunks[i].end_line));

    let mut prev_end = 0usize;
    for &i in &order {
        let c = &chunks[i];
        if c.start_line == 0 || c.end_line < c.start_line || c.end_line > total_lines {
            return Err(CoreError::Validation(format!(
                "chunk {i} line range {}..={} is out of bounds (file has {total_lines} lines)",
                c.start_line, c.end_line
            )));
        }
        if prev_end >= c.start_line {
            return Err(CoreError::Validation(format!(
                "chunk {i} ({}..={}) overlaps an earlier chunk ending at line {prev_end}",
                c.start_line, c.end_line
            )));
        }
        prev_end = c.end_line;
        validate_chunk_match(lines, i, c)?;
    }
    Ok(order)
}

fn validate_chunk_match(lines: &[String], idx: usize, c: &ReplaceChunk) -> CoreResult<()> {
    let slice = lines[c.start_line - 1..c.end_line].join("\n");
    let target_norm = c.target_content.replace("\r\n", "\n");
    let count = slice.matches(&target_norm).count();
    if count == 0 {
        return Err(CoreError::Validation(format!(
            "chunk {idx} target_content not found within lines {}..={}",
            c.start_line, c.end_line
        )));
    }
    if count > 1 && !c.allow_multiple {
        return Err(CoreError::Validation(format!(
            "chunk {idx} target_content matched {count} times within lines {}..={} and allow_multiple=false",
            c.start_line, c.end_line
        )));
    }
    Ok(())
}

fn apply_chunks_bottom_to_top(
    mut lines: Vec<String>,
    chunks: &[ReplaceChunk],
    ascending_order: &[usize],
) -> (Vec<String>, usize) {
    let mut total_replacements = 0usize;
    for &i in ascending_order.iter().rev() {
        let c = &chunks[i];
        let slice = lines[c.start_line - 1..c.end_line].join("\n");
        let target_norm = c.target_content.replace("\r\n", "\n");
        let replacement_norm = c.replacement_content.replace("\r\n", "\n");
        total_replacements += slice.matches(&target_norm).count();
        let replaced = slice.replace(&target_norm, &replacement_norm);
        let new_lines: Vec<String> = if replaced.is_empty() {
            Vec::new()
        } else {
            replaced.split('\n').map(str::to_string).collect()
        };
        lines.splice(c.start_line - 1..c.end_line, new_lines);
    }
    (lines, total_replacements)
}

fn req_chunk_usize(item: &Value, key: &str, idx: usize) -> CoreResult<usize> {
    item.get(key)
        .and_then(Value::as_u64)
        .map(|v| v as usize)
        .ok_or_else(|| CoreError::Validation(format!("chunk {idx} missing integer '{key}'")))
}

fn req_chunk_str<'a>(item: &'a Value, key: &str, idx: usize) -> CoreResult<&'a str> {
    item.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| CoreError::Validation(format!("chunk {idx} missing string '{key}'")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn multi_replace_applies_unsorted_chunks_and_preserves_crlf() {
        let tmp = TempDir::new().unwrap();
        let file = tmp.path().join("demo.rs");
        fs::write(&file, "a\r\nb\r\nc\r\nd\r\ne\r\n").unwrap();

        let chunks = vec![
            ReplaceChunk {
                start_line: 4,
                end_line: 5,
                target_content: "d\ne".into(),
                replacement_content: "D1\nD2\nE".into(),
                allow_multiple: false,
            },
            ReplaceChunk {
                start_line: 1,
                end_line: 2,
                target_content: "a\nb".into(),
                replacement_content: "A".into(),
                allow_multiple: false,
            },
        ];

        let res = exec_multi_replace_file_content(&file, &chunks).unwrap();
        assert_eq!(res["chunks_applied"], 2);
        assert_eq!(res["total_replacements"], 2);
        assert_eq!(res["line_ending"], "CRLF");
        assert_eq!(fs::read_to_string(&file).unwrap(), "A\r\nc\r\nD1\r\nD2\r\nE\r\n");
    }

    #[test]
    fn multi_replace_is_atomic_on_overlap_or_missing_or_ambiguous_chunk() {
        let tmp = TempDir::new().unwrap();
        let file = tmp.path().join("atomic.txt");
        let original = "one\ntwo\nfoo\nfoo\nfive\n";
        fs::write(&file, original).unwrap();

        // Missing second chunk must leave first chunk unapplied
        let missing = vec![
            ReplaceChunk {
                start_line: 1,
                end_line: 1,
                target_content: "one".into(),
                replacement_content: "ONE".into(),
                allow_multiple: false,
            },
            ReplaceChunk {
                start_line: 5,
                end_line: 5,
                target_content: "NOPE".into(),
                replacement_content: "X".into(),
                allow_multiple: false,
            },
        ];
        assert!(exec_multi_replace_file_content(&file, &missing).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), original);

        // Overlapping ranges rejected
        let overlap = vec![
            ReplaceChunk {
                start_line: 1,
                end_line: 3,
                target_content: "one".into(),
                replacement_content: "ONE".into(),
                allow_multiple: false,
            },
            ReplaceChunk {
                start_line: 3,
                end_line: 4,
                target_content: "foo".into(),
                replacement_content: "bar".into(),
                allow_multiple: true,
            },
        ];
        assert!(exec_multi_replace_file_content(&file, &overlap).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), original);

        // Ambiguous match without allow_multiple rejected
        let ambiguous = vec![ReplaceChunk {
            start_line: 3,
            end_line: 4,
            target_content: "foo".into(),
            replacement_content: "bar".into(),
            allow_multiple: false,
        }];
        assert!(exec_multi_replace_file_content(&file, &ambiguous).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), original);
    }

    #[test]
    fn parse_rejects_empty_or_oversized_chunk_arrays() {
        assert!(parse_replace_chunks(&json!({ "chunks": [] })).is_err());
        let too_many: Vec<Value> = (0..51)
            .map(|_| json!({ "start_line": 1, "end_line": 1, "target_content": "a", "replacement_content": "b" }))
            .collect();
        assert!(parse_replace_chunks(&json!({ "chunks": too_many })).is_err());
    }
}
