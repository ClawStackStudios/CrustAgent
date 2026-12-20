use std::fs;
use std::path::PathBuf;
use std::sync::OnceLock;

use regex::Regex;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::brain::db::BrainDb;
use crate::brain::types::{ArtifactKind, ArtifactRecord};
use crate::brain::{ensure_real_dir, write_file_0600, BrainPaths};
use crate::error::{CoreError, CoreResult};
use crate::security::redactor::Redactor;

const MAX_ARTIFACT_BYTES: usize = 2 * 1024 * 1024;
const WINDOWS_RESERVED: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn resolve_artifact_kind(kind: Option<&str>, filename: &str) -> ArtifactKind {
    match kind.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("task_list") => ArtifactKind::TaskList,
        Some("walkthrough") => ArtifactKind::Walkthrough,
        Some("plan") => ArtifactKind::Plan,
        Some("general") => ArtifactKind::General,
        _ if filename.eq_ignore_ascii_case("task_list.md") => ArtifactKind::TaskList,
        _ if filename.eq_ignore_ascii_case("walkthrough.md") => ArtifactKind::Walkthrough,
        _ => ArtifactKind::General,
    }
}

pub fn validate_artifact_filename(filename: &str) -> CoreResult<()> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,127}\.md$").expect("valid artifact regex")
    });
    if filename.is_empty()
        || filename.len() > 128
        || filename.contains("..")
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains('\0')
        || !re.is_match(filename)
    {
        return Err(CoreError::Validation(format!(
            "invalid artifact filename '{filename}': must match ^[A-Za-z0-9][A-Za-z0-9._-]{{0,127}}\\.md$ without '..'"
        )));
    }
    let stem = filename
        .strip_suffix(".md")
        .unwrap_or(filename)
        .to_ascii_uppercase();
    if WINDOWS_RESERVED.contains(&stem.as_str()) {
        return Err(CoreError::Validation(format!(
            "artifact filename '{filename}' uses a reserved OS name"
        )));
    }
    Ok(())
}

pub fn derive_summary(content: &str) -> String {
    let mut lines = Vec::new();
    for line in content.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with("```") {
            if !lines.is_empty() {
                break;
            }
            continue;
        }
        lines.push(t);
        if lines.join(" ").len() >= 180 {
            break;
        }
    }
    let joined = lines.join(" ");
    let clipped: String = joined.chars().take(200).collect();
    if clipped.is_empty() {
        "Markdown artifact".to_string()
    } else {
        clipped
    }
}

#[allow(clippy::too_many_arguments)]
pub fn exec_write_artifact(
    db: &BrainDb, paths: &BrainPaths, redactor: &Redactor, conversation_id: &str,
    filename: &str, title: &str, summary: Option<&str>, content: &str,
) -> CoreResult<(ArtifactRecord, bool, Value)> {
    exec_write_artifact_with_options(db, paths, redactor, conversation_id, filename, title, summary, content, None, false)
}

/// Write a Markdown artifact + `.metadata.json` sidecar with `artifact_kind` and `push_to_user`.
#[allow(clippy::too_many_arguments)]
pub fn exec_write_artifact_with_options(
    db: &BrainDb,
    paths: &BrainPaths,
    redactor: &Redactor,
    conversation_id: &str,
    filename: &str,
    title: &str,
    summary: Option<&str>,
    content: &str,
    artifact_kind: Option<&str>,
    push_to_user: bool,
) -> CoreResult<(ArtifactRecord, bool, Value)> {
    exec_write_artifact_full(
        db,
        paths,
        redactor,
        conversation_id,
        filename,
        title,
        summary,
        content,
        artifact_kind,
        push_to_user,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn exec_write_artifact_full(
    db: &BrainDb,
    paths: &BrainPaths,
    redactor: &Redactor,
    conversation_id: &str,
    filename: &str,
    title: &str,
    summary: Option<&str>,
    content: &str,
    artifact_kind: Option<&str>,
    push_to_user: bool,
    request_feedback: bool,
) -> CoreResult<(ArtifactRecord, bool, Value)> {
    let kind = resolve_artifact_kind(artifact_kind, filename);
    Uuid::parse_str(conversation_id)
        .map_err(|_| CoreError::Validation("invalid conversation_id UUID".into()))?;
    validate_artifact_filename(filename)?;

    let scrubbed = redactor.redact(content);
    if scrubbed.len() > MAX_ARTIFACT_BYTES {
        return Err(CoreError::Validation(
            "artifact exceeds 2 MiB size limit".into(),
        ));
    }

    let artifacts_dir = paths.conversation_artifacts_dir(conversation_id);
    ensure_real_dir(&paths.conversation_dir(conversation_id))?;
    ensure_real_dir(&artifacts_dir)?;

    let canonical_dir = fs::canonicalize(&artifacts_dir)?;
    let target = canonical_dir.join(filename);
    if target.parent() != Some(canonical_dir.as_path()) {
        return Err(CoreError::BoundaryViolation(
            "artifact target escaped artifacts directory".into(),
        ));
    }
    if let Ok(meta) = fs::symlink_metadata(&target) {
        if meta.file_type().is_symlink() {
            return Err(CoreError::BoundaryViolation(
                "refusing to overwrite symlinked artifact".into(),
            ));
        }
    }

    let tmp = canonical_dir.join(format!(".tmp.{}", Uuid::new_v4().simple()));
    write_file_0600(&tmp, scrubbed.as_bytes())?;
    fs::rename(&tmp, &target)?;

    let rel_path = format!("{conversation_id}/artifacts/{filename}");
    let clean_title = if title.trim().is_empty() {
        filename.to_string()
    } else {
        redactor.redact(title.trim())
    };
    let clean_summary = summary
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| redactor.redact(s))
        .unwrap_or_else(|| derive_summary(&scrubbed));

    let (record, created) = db.upsert_artifact_with_kind(
        conversation_id,
        filename,
        &clean_title,
        &clean_summary,
        &rel_path,
        kind,
        push_to_user,
    )?;

    // Write companion `<filename>.metadata.json` sidecar (Antigravity pattern)
    let sidecar_name = format!("{filename}.metadata.json");
    let sidecar_path = canonical_dir.join(&sidecar_name);
    let sidecar_json = serde_json::to_string_pretty(&json!({
        "artifact_id": record.id,
        "conversation_id": record.conversation_id,
        "filename": record.filename,
        "title": record.title,
        "summary": record.summary,
        "artifact_kind": kind.as_str(),
        "push_to_user": push_to_user,
        "request_feedback": request_feedback,
        "created_at": record.created_at,
        "updated_at": record.updated_at,
    }))?;
    let tmp_meta = canonical_dir.join(format!(".tmp.meta.{}", Uuid::new_v4().simple()));
    write_file_0600(&tmp_meta, sidecar_json.as_bytes())?;
    fs::rename(&tmp_meta, &sidecar_path)?;

    let tool_out = json!({
        "artifact_id": record.id,
        "filename": record.filename,
        "title": record.title,
        "summary": record.summary,
        "artifact_kind": kind.as_str(),
        "push_to_user": push_to_user,
        "request_feedback": request_feedback,
        "created_at": record.created_at,
        "updated_at": record.updated_at,
        "action": if created { "created" } else { "updated" },
        "bytes_written": scrubbed.len()
    });
    Ok((record, created, tool_out))
}

pub fn read_artifact_content(
    db: &BrainDb,
    paths: &BrainPaths,
    conversation_id: &str,
    artifact_id: &str,
) -> CoreResult<(ArtifactRecord, String)> {
    let record = db.get_artifact(conversation_id, artifact_id)?;
    validate_artifact_filename(&record.filename)?;
    let artifacts_dir = fs::canonicalize(paths.conversation_artifacts_dir(conversation_id))?;
    let target: PathBuf = artifacts_dir.join(&record.filename);
    if target.parent() != Some(artifacts_dir.as_path()) {
        return Err(CoreError::BoundaryViolation(
            "artifact path escapes conversation artifacts dir".into(),
        ));
    }
    let content = fs::read_to_string(&target)?;
    Ok((record, content))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn rejects_traversal_and_upserts_case_insensitively() {
        for bad in ["../.bashrc", "a/b.md", ".hidden.md", "foo..bar.md", "CON.md", "x.html"] {
            assert!(validate_artifact_filename(bad).is_err(), "must reject {bad}");
        }
        assert!(validate_artifact_filename("INTENT.md").is_ok());

        let tmp = TempDir::new().unwrap();
        let paths = BrainPaths::from_root(tmp.path().join("brain"));
        let db = BrainDb::open_paths(&paths).unwrap();
        let ws = db.add_or_get_workspace("W", "/tmp/w", None, false).unwrap();
        let conv = db.create_conversation(&ws.id, "C", None).unwrap();
        let redactor = Redactor::new();

        let (a1, c1, _) = exec_write_artifact(
            &db,
            &paths,
            &redactor,
            &conv.id,
            "Plan.md",
            "Plan",
            Some("Initial plan summary"),
            "Secret sk-or-v1-1234567890abcdef",
        )
        .unwrap();
        assert!(c1);
        assert!(paths
            .conversation_artifacts_dir(&conv.id)
            .join("Plan.md.metadata.json")
            .exists());
        let (_, body) = read_artifact_content(&db, &paths, &conv.id, &a1.id).unwrap();
        assert!(!body.contains("1234567890abcdef"));
        assert!(body.contains("[REDACTED]"));

        // Case-insensitive update preserves single DB row
        let (a2, c2, _) = exec_write_artifact(
            &db, &paths, &redactor, &conv.id, "plan.md", "Plan v2", None, "Updated body text",
        )
        .unwrap();
        assert!(!c2);
        assert_eq!(a1.id, a2.id);
        assert_eq!(db.list_artifacts(&conv.id).unwrap().len(), 1);

        let (_, _, push_out) = exec_write_artifact_with_options(
            &db,
            &paths,
            &redactor,
            &conv.id,
            "task_list.md",
            "Task List",
            None,
            "- [x] Step 1\n- [ ] Step 2",
            Some("task_list"),
            true,
        )
        .unwrap();
        assert_eq!(push_out["artifact_kind"], "task_list");
        assert_eq!(push_out["push_to_user"], true);
        let meta_raw = fs::read_to_string(
            paths
                .conversation_artifacts_dir(&conv.id)
                .join("task_list.md.metadata.json"),
        )
        .unwrap();
        let meta: Value = serde_json::from_str(&meta_raw).unwrap();
        assert_eq!(meta["artifact_kind"], "task_list");
        assert_eq!(meta["push_to_user"], true);
    }
}
