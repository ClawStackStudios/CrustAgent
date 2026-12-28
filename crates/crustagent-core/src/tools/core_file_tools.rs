use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::brain::bootstrap_budget::{trim_head_tail_utf8, CoreFileKind, NEAR_LIMIT_RATIO};
use crate::brain::{write_file_0600, BrainPaths};
use crate::error::{CoreError, CoreResult};

fn reject_symlink(path: &Path) -> CoreResult<()> {
    if let Ok(meta) = fs::symlink_metadata(path) {
        if meta.file_type().is_symlink() {
            return Err(CoreError::BoundaryViolation(format!(
                "refusing symlinked global core file '{}'",
                path.display()
            )));
        }
    }
    Ok(())
}

/// Enum-restricted read/write tool for global `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md`.
/// Never accepts arbitrary paths, never touches workspace directories, never touches `vault.enc`.
pub fn exec_brain_core_file(paths: &BrainPaths, args: &Value) -> CoreResult<Value> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .unwrap_or("read")
        .trim();
    let raw_file = args
        .get("file")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            CoreError::Validation(
                "missing required 'file' (IDENTITY.md | SOUL.md | USER.md | TOOLS.md)".into(),
            )
        })?;
    let kind = CoreFileKind::from_filename(raw_file).ok_or_else(|| {
        CoreError::Validation(format!(
            "unsupported core file '{raw_file}' (expected IDENTITY.md, SOUL.md, USER.md, or TOOLS.md)"
        ))
    })?;

    let path = paths.global_core_file_path(kind);
    reject_symlink(&path)?;
    let max_chars = kind.max_chars();

    match action {
        "read" => {
            if !path.is_file() {
                return Ok(json!({
                    "file": kind.filename(),
                    "path": path.display().to_string(),
                    "exists": false,
                    "char_count": 0,
                    "max_chars": max_chars,
                    "content": ""
                }));
            }
            let raw = fs::read_to_string(&path)?;
            let char_count = raw.trim().chars().count();
            let (content, truncated) = trim_head_tail_utf8(&raw, max_chars, kind.filename());
            let near_limit = (char_count as f64) >= (max_chars as f64) * NEAR_LIMIT_RATIO;
            Ok(json!({
                "file": kind.filename(),
                "path": path.display().to_string(),
                "exists": true,
                "char_count": char_count,
                "max_chars": max_chars,
                "near_limit": near_limit,
                "truncated": truncated,
                "content": content
            }))
        }
        "write" => {
            let content = args
                .get("content")
                .and_then(Value::as_str)
                .ok_or_else(|| CoreError::Validation("missing required 'content' for write".into()))?;
            let char_count = content.trim().chars().count();
            if char_count > max_chars {
                return Err(CoreError::Validation(format!(
                    "{} exceeds cap ({char_count} > {max_chars} chars). Tighten it before saving.",
                    kind.filename()
                )));
            }
            write_file_0600(&path, content.as_bytes())?;
            Ok(json!({
                "file": kind.filename(),
                "path": path.display().to_string(),
                "exists": true,
                "char_count": char_count,
                "max_chars": max_chars,
                "near_limit": (char_count as f64) >= (max_chars as f64) * NEAR_LIMIT_RATIO,
                "saved": true
            }))
        }
        other => Err(CoreError::Validation(format!(
            "invalid brain_core_file action '{other}' (expected 'read' or 'write')"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::TempDir;

    #[test]
    fn core_file_tool_reads_missing_writes_and_enforces_caps() {
        let tmp = TempDir::new().unwrap();
        let paths = BrainPaths::from_root(tmp.path().join("brain"));
        paths.bootstrap().unwrap();

        let missing = exec_brain_core_file(&paths, &json!({"action": "read", "file": "USER.md"})).unwrap();
        assert_eq!(missing["exists"], false);

        let saved = exec_brain_core_file(
            &paths,
            &json!({"action": "write", "file": "USER.md", "content": "Name: Lucas\nPrefer: concise"}),
        )
        .unwrap();
        assert_eq!(saved["saved"], true);
        assert!(paths.global_user_md().is_file());

        let read_back = exec_brain_core_file(&paths, &json!({"action": "read", "file": "USER.md"})).unwrap();
        assert_eq!(read_back["exists"], true);
        assert_eq!(read_back["content"], "Name: Lucas\nPrefer: concise");

        let too_big = "x".repeat(4_001);
        let err = exec_brain_core_file(
            &paths,
            &json!({"action": "write", "file": "USER.md", "content": too_big}),
        );
        assert!(err.is_err());

        let bad_file = exec_brain_core_file(
            &paths,
            &json!({"action": "read", "file": "../vault.enc"}),
        );
        assert!(bad_file.is_err());
    }
}
