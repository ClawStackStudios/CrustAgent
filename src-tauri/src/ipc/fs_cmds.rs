use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::State;

use crustagent_core::error::CoreError;
use crustagent_core::security::boundary::canonicalize_existing_dir;

use crate::ipc::{map_err, AppState, IpcResult};

const MAX_DIR_ENTRIES: usize = 200;
const MAX_PREVIEW_BYTES: u64 = 256 * 1024;
const SKIP_DIRS: &[&str] = &[".git", "node_modules", "target", "dist", "__pycache__"];

#[derive(Debug, Serialize)]
pub struct WorkspaceFsEntry {
    pub name: String,
    pub rel_path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct WorkspaceFilePreview {
    pub rel_path: String,
    pub content: String,
    pub size: u64,
    pub truncated: bool,
}

fn resolve_inside_workspace(
    state: &AppState,
    workspace_id: &str,
    rel_path: Option<&str>,
) -> IpcResult<(PathBuf, PathBuf)> {
    let ws = state
        .db
        .get_workspace(workspace_id)
        .map_err(|e| map_err(e, &state.redactor))?;
    let root = canonicalize_existing_dir(Path::new(&ws.root_path))
        .map_err(|e| map_err(e, &state.redactor))?;
    let candidate = match rel_path.map(str::trim).filter(|s| !s.is_empty()) {
        Some(rel) => root.join(rel),
        None => root.clone(),
    };
    let resolved = fs::canonicalize(&candidate)
        .map_err(|e| map_err(CoreError::Validation(format!("path not found: {e}")), &state.redactor))?;
    if !resolved.starts_with(&root) {
        return Err(map_err(
            CoreError::Validation("workspace file browser path escapes workspace root".into()),
            &state.redactor,
        ));
    }
    Ok((root, resolved))
}

#[tauri::command]
pub fn list_workspace_dir(
    state: State<'_, AppState>,
    workspace_id: String,
    rel_path: Option<String>,
) -> IpcResult<Vec<WorkspaceFsEntry>> {
    let (root, dir) = resolve_inside_workspace(&state, &workspace_id, rel_path.as_deref())?;
    if !dir.is_dir() {
        return Err(map_err(
            CoreError::Validation("target is not a directory".into()),
            &state.redactor,
        ));
    }
    let mut entries = Vec::new();
    let rd = fs::read_dir(&dir)
        .map_err(|e| map_err(CoreError::Validation(format!("failed reading directory: {e}")), &state.redactor))?;

    for item in rd.flatten() {
        let name = item.file_name().to_string_lossy().to_string();
        let meta = match item.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };
        let is_dir = meta.is_dir();
        if is_dir && SKIP_DIRS.contains(&name.as_str()) {
            continue;
        }
        let path = item.path();
        let rel = match path.strip_prefix(&root) {
            Ok(p) => p.to_string_lossy().replace('\\', "/"),
            Err(_) => continue,
        };
        entries.push(WorkspaceFsEntry {
            name,
            rel_path: rel,
            is_dir,
            size: if is_dir { None } else { Some(meta.len()) },
        });
    }

    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    entries.truncate(MAX_DIR_ENTRIES);
    Ok(entries)
}

#[tauri::command]
pub fn read_workspace_file(
    state: State<'_, AppState>,
    workspace_id: String,
    rel_path: String,
) -> IpcResult<WorkspaceFilePreview> {
    let (root, file_path) = resolve_inside_workspace(&state, &workspace_id, Some(&rel_path))?;
    if !file_path.is_file() {
        return Err(map_err(
            CoreError::Validation("target is not a regular file".into()),
            &state.redactor,
        ));
    }
    let meta = fs::metadata(&file_path)
        .map_err(|e| map_err(CoreError::Validation(format!("failed stat file: {e}")), &state.redactor))?;
    let size = meta.len();
    let truncated = size > MAX_PREVIEW_BYTES;
    let file = fs::File::open(&file_path)
        .map_err(|e| map_err(CoreError::Validation(format!("failed opening file: {e}")), &state.redactor))?;
    let mut buf = Vec::new();
    file.take(MAX_PREVIEW_BYTES)
        .read_to_end(&mut buf)
        .map_err(|e| map_err(CoreError::Validation(format!("failed reading file: {e}")), &state.redactor))?;

    if buf.contains(&0) {
        return Err(map_err(
            CoreError::Validation("binary file preview is not supported".into()),
            &state.redactor,
        ));
    }
    let text = String::from_utf8(buf).map_err(|_| {
        map_err(
            CoreError::Validation("file is not valid UTF-8 text".into()),
            &state.redactor,
        )
    })?;
    let clean_rel = file_path
        .strip_prefix(&root)
        .unwrap_or(&file_path)
        .to_string_lossy()
        .replace('\\', "/");

    Ok(WorkspaceFilePreview {
        rel_path: clean_rel,
        content: state.redactor.redact(&text),
        size,
        truncated,
    })
}
