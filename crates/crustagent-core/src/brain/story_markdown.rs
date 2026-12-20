use std::collections::HashMap;
use std::sync::{Arc, Mutex as StdMutex};

use sha2::{Digest, Sha256};
use tokio::sync::Mutex as AsyncMutex;

use crate::brain::types::{BrainEntryRecord, BrainEntryStatus, BrainTier};

pub const ENTRY_END_MARKER: &str = "<!-- /crustagent:entry -->";

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BrainTarget {
    GlobalPromoted,
    ProjectStory(String),
}

impl BrainTarget {
    pub fn key(&self) -> String {
        match self {
            Self::GlobalPromoted => "global:promoted".to_string(),
            Self::ProjectStory(ws) => format!("project:{ws}"),
        }
    }
}

#[derive(Clone, Default)]
pub struct BrainLockRegistry {
    locks: Arc<StdMutex<HashMap<BrainTarget, Arc<AsyncMutex<()>>>>>,
}

impl BrainLockRegistry {
    pub fn lock_for(&self, target: &BrainTarget) -> Arc<AsyncMutex<()>> {
        let mut map = self
            .locks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.entry(target.clone())
            .or_insert_with(|| Arc::new(AsyncMutex::new(())))
            .clone()
    }
}

#[derive(Debug, Clone)]
pub struct ReflectUpdate {
    pub id: String,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub status: Option<BrainEntryStatus>,
}

pub fn sanitize_entry_text(s: &str) -> String {
    s.replace(ENTRY_END_MARKER, "<!-- /entry -->")
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub fn render_markdown(header: &str, entries: &[BrainEntryRecord]) -> String {
    let mut out = String::from(header);
    for e in entries {
        let badge = match e.status {
            BrainEntryStatus::Open => "Open",
            BrainEntryStatus::Verified => "Verified",
        };
        let verified_attr = e
            .last_verified_at
            .as_deref()
            .map(|v| format!(" verified={v}"))
            .unwrap_or_default();
        let session_attr = e
            .conversation_id
            .as_deref()
            .map(|c| format!(" session={c}"))
            .unwrap_or_default();
        let refs_attr = if e.artifact_refs.is_empty() {
            String::new()
        } else {
            format!(" refs={}", e.artifact_refs.join(","))
        };
        let src_note = e
            .source_project
            .as_deref()
            .map(|p| format!(" · from `{p}`"))
            .unwrap_or_default();
        let refs_note = if e.artifact_refs.is_empty() {
            String::new()
        } else {
            format!(" · refs: {}", e.artifact_refs.join(", "))
        };
        out.push_str(&format!(
            "\n<!-- crustagent:entry id={} status={} created={} updated={}{}{}{} -->\n## [{}] {}\n*Created: {} · Updated: {} · `{}`{}{}*\n\n{}\n{}\n",
            e.id,
            e.status.as_str(),
            e.created_at,
            e.updated_at,
            verified_attr,
            session_attr,
            refs_attr,
            badge,
            e.summary,
            e.created_at,
            e.updated_at,
            e.id,
            src_note,
            refs_note,
            e.content,
            ENTRY_END_MARKER
        ));
    }
    out
}

pub fn parse_marked_entries(text: &str) -> Vec<(String, BrainEntryStatus, String, String)> {
    let mut results = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("<!-- crustagent:entry ") {
        let after_start = &rest[start + "<!-- crustagent:entry ".len()..];
        let Some(tag_end) = after_start.find("-->") else {
            break;
        };
        let attrs = &after_start[..tag_end];
        let after_tag = &after_start[tag_end + 3..];
        let Some(end_idx) = after_tag.find(ENTRY_END_MARKER) else {
            break;
        };
        let block = after_tag[..end_idx].trim();
        let id = extract_attr(attrs, "id");
        let status = extract_attr(attrs, "status")
            .and_then(|s| BrainEntryStatus::parse(&s))
            .unwrap_or(BrainEntryStatus::Open);

        if let Some(id_val) = id {
            let mut lines = block.lines();
            let heading = lines.next().unwrap_or("").trim();
            let summary = heading
                .trim_start_matches('#')
                .trim()
                .trim_start_matches("[Verified]")
                .trim_start_matches("[Open]")
                .trim()
                .to_string();
            let remaining: Vec<&str> = lines.collect();
            let body_start = if remaining.first().map(|l| l.starts_with('*')).unwrap_or(false) {
                1
            } else {
                0
            };
            let body = remaining[body_start..].join("\n").trim().to_string();
            if !summary.is_empty() && !body.is_empty() {
                results.push((id_val, status, summary, body));
            }
        }
        rest = &after_tag[end_idx + ENTRY_END_MARKER.len()..];
    }
    results
}

fn extract_attr(attrs: &str, name: &str) -> Option<String> {
    let prefix = format!("{name}=");
    attrs
        .split_whitespace()
        .find_map(|tok| tok.strip_prefix(&prefix).map(str::to_string))
}

pub fn pack_entries_for_prompt(
    entries: &[BrainEntryRecord],
    max_tokens: usize,
    prioritize_open: bool,
) -> String {
    if entries.is_empty() {
        return String::new();
    }
    let char_budget = max_tokens * 4;
    let mut selected_indices: Vec<usize> = Vec::new();
    let mut used = 0usize;

    let mut ordered: Vec<usize> = (0..entries.len()).collect();
    ordered.sort_by(|&a, &b| {
        if prioritize_open {
            let a_open = entries[a].status == BrainEntryStatus::Open;
            let b_open = entries[b].status == BrainEntryStatus::Open;
            b_open
                .cmp(&a_open)
                .then_with(|| entries[b].updated_at.cmp(&entries[a].updated_at))
        } else {
            entries[b].updated_at.cmp(&entries[a].updated_at)
        }
    });

    for idx in ordered {
        let e = &entries[idx];
        let line = format_prompt_entry(e);
        if used + line.len() > char_budget && !selected_indices.is_empty() {
            continue;
        }
        used += line.len();
        selected_indices.push(idx);
    }

    let omitted = entries.len().saturating_sub(selected_indices.len());
    selected_indices.sort_by(|&a, &b| entries[b].updated_at.cmp(&entries[a].updated_at));

    let mut out = String::new();
    for idx in selected_indices {
        out.push_str(&format_prompt_entry(&entries[idx]));
    }
    if omitted > 0 {
        out.push_str(&format!(
            "\n({omitted} older entries omitted to fit budget; call `story_reflect` to inspect or `brain_forget` to prune.)\n"
        ));
    }
    out
}

pub fn format_prompt_entry(e: &BrainEntryRecord) -> String {
    let tag = match e.status {
        BrainEntryStatus::Open => "Open",
        BrainEntryStatus::Verified => "Verified",
    };
    if e.tier == BrainTier::Promoted {
        let verified = e.last_verified_at.as_deref().unwrap_or(&e.updated_at);
        return format!(
            "- [{} | {} | promoted: {} | verified: {}] **{}**: {}\n",
            e.id, tag, e.created_at, verified, e.summary, e.content
        );
    }
    let session_part = e
        .conversation_id
        .as_deref()
        .map(|c| {
            let short: String = c.chars().take(8).collect();
            format!(" | session: {short}")
        })
        .unwrap_or_default();
    let refs_part = if e.artifact_refs.is_empty() {
        String::new()
    } else {
        format!(" | refs: {}", e.artifact_refs.join(","))
    };
    format!(
        "- [{} | {} | created: {} | updated: {}{}{}] **{}**: {}\n",
        e.id, tag, e.created_at, e.updated_at, session_part, refs_part, e.summary, e.content
    )
}
