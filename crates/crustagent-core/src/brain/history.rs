use std::fs;
use std::path::Path;

use chrono::Utc;
use serde::{Deserialize, Serialize};

use crate::brain::{write_file_0600, BrainPaths};
use crate::error::CoreResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub user_name: Option<String>,
    pub workspace: String,
    pub workspace_id: String,
    pub title: String,
    pub started_at: String,
    pub last_active_at: String,
    pub story_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub user_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred_address: Option<String>,
    pub updated_at: String,
}

pub fn read_all_history(paths: &BrainPaths) -> CoreResult<Vec<HistoryEntry>> {
    let path = paths.history_jsonl_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path)?;
    let mut entries: Vec<HistoryEntry> = raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<HistoryEntry>(l).ok())
        .collect();
    entries.sort_by(|a, b| b.last_active_at.cmp(&a.last_active_at));
    Ok(entries)
}

pub fn read_history_filtered(
    paths: &BrainPaths,
    workspace_id: Option<&str>,
    user_name: Option<&str>,
    limit: usize,
) -> CoreResult<Vec<HistoryEntry>> {
    let all = read_all_history(paths)?;
    let filtered = all
        .into_iter()
        .filter(|e| {
            if let Some(ws) = workspace_id {
                if e.workspace_id != ws {
                    return false;
                }
            }
            if let Some(uname) = user_name {
                let target = uname.trim().to_ascii_lowercase();
                let matches = e
                    .user_name
                    .as_deref()
                    .map(|u| u.trim().to_ascii_lowercase() == target)
                    .unwrap_or(false);
                if !matches {
                    return false;
                }
            }
            true
        })
        .take(limit)
        .collect();
    Ok(filtered)
}

pub fn upsert_history_entry(paths: &BrainPaths, entry: &HistoryEntry) -> CoreResult<()> {
    let mut entries = read_all_history(paths)?;
    if let Some(pos) = entries.iter().position(|e| e.id == entry.id) {
        entries[pos] = entry.clone();
    } else {
        entries.push(entry.clone());
    }
    entries.sort_by(|a, b| b.last_active_at.cmp(&a.last_active_at));
    write_history_entries(paths, &entries)
}

pub fn remove_history_entry(paths: &BrainPaths, conv_id: &str) -> CoreResult<()> {
    let mut entries = read_all_history(paths)?;
    let before = entries.len();
    entries.retain(|e| e.id != conv_id);
    if entries.len() != before {
        write_history_entries(paths, &entries)?;
    }
    Ok(())
}

fn write_history_entries(paths: &BrainPaths, entries: &[HistoryEntry]) -> CoreResult<()> {
    let target = paths.history_jsonl_path();
    let mut out = String::new();
    for entry in entries {
        out.push_str(&serde_json::to_string(entry)?);
        out.push('\n');
    }
    let tmp = paths
        .crustagent_home()
        .join(format!(".tmp.history.{}.jsonl", std::process::id()));
    write_file_0600(&tmp, out.as_bytes())?;
    fs::rename(&tmp, &target)?;
    Ok(())
}

pub fn read_user_profile(path: &Path) -> Option<UserProfile> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<UserProfile>(&raw).ok()
}

pub fn write_user_profile(path: &Path, user_name: &str, preferred_address: Option<&str>) -> CoreResult<UserProfile> {
    if let Some(parent) = path.parent() {
        crate::brain::ensure_real_dir(parent)?;
    }
    let profile = UserProfile {
        user_name: user_name.trim().to_string(),
        preferred_address: preferred_address
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        updated_at: Utc::now().to_rfc3339(),
    };
    let json = serde_json::to_string_pretty(&profile)?;
    write_file_0600(path, json.as_bytes())?;
    Ok(profile)
}

/// Resolve the most likely user profile: session profile -> global brain profile -> latest history entry.
pub fn resolve_effective_user_profile(
    paths: &BrainPaths,
    conversation_id: &str,
) -> Option<UserProfile> {
    if let Some(p) = read_user_profile(&paths.conversation_user_profile_path(conversation_id)) {
        return Some(p);
    }
    if let Some(p) = read_user_profile(&paths.global_user_profile_path()) {
        return Some(p);
    }
    if let Ok(entries) = read_all_history(paths) {
        if let Some(name) = entries.into_iter().find_map(|e| e.user_name) {
            return Some(UserProfile {
                user_name: name,
                preferred_address: None,
                updated_at: Utc::now().to_rfc3339(),
            });
        }
    }
    None
}
