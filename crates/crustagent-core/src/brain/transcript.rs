use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::brain::{ensure_real_dir, set_file_0600, BrainPaths};
use crate::error::CoreResult;
use crate::security::redactor::Redactor;

const COMPACT_FIELD_CAP: usize = 600;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TranscriptStepType {
    UserInput,
    AgentResponse,
    ToolCall,
    Thinking,
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptToolCall {
    pub id: String,
    pub name: String,
    pub args: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptEntry {
    pub step_index: usize,
    #[serde(rename = "type")]
    pub step_type: TranscriptStepType,
    #[serde(default)]
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thinking: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<TranscriptToolCall>,
    pub status: String,
    pub created_at: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub truncated_fields: Vec<String>,
}

#[allow(clippy::too_many_arguments)]
pub fn append_transcript_step(
    paths: &BrainPaths,
    redactor: &Redactor,
    conv_id: &str,
    step_type: TranscriptStepType,
    content: &str,
    thinking: Option<&str>,
    tool_calls: Vec<TranscriptToolCall>,
    status: &str,
) -> CoreResult<TranscriptEntry> {
    let conv_dir = paths.conversation_dir(conv_id);
    ensure_real_dir(&conv_dir)?;

    let full_path = paths.conversation_transcript_full_path(conv_id);
    let compact_path = paths.conversation_transcript_compact_path(conv_id);
    let step_index = next_step_index(&full_path);
    let created_at = Utc::now().to_rfc3339();

    let redacted_calls: Vec<TranscriptToolCall> = tool_calls
        .into_iter()
        .map(|tc| TranscriptToolCall {
            id: tc.id,
            name: tc.name,
            args: tc.args,
            result: tc.result.map(|r| redactor.redact(&r)),
        })
        .collect();

    let full_entry = TranscriptEntry {
        step_index,
        step_type,
        content: redactor.redact(content),
        thinking: thinking.map(|t| redactor.redact(t)),
        tool_calls: redacted_calls,
        status: status.to_string(),
        created_at,
        truncated_fields: Vec::new(),
    };

    append_jsonl_line(&full_path, &full_entry)?;
    let compact_entry = compact_entry_from(&full_entry);
    append_jsonl_line(&compact_path, &compact_entry)?;
    Ok(full_entry)
}

/// Walk transcript backwards (`step_index DESC`), returning up to `tail` entries.
pub fn read_transcript_tail(
    paths: &BrainPaths,
    conv_id: &str,
    tail: usize,
    full: bool,
) -> CoreResult<Vec<TranscriptEntry>> {
    let primary = if full {
        paths.conversation_transcript_full_path(conv_id)
    } else {
        paths.conversation_transcript_compact_path(conv_id)
    };
    let path = if primary.exists() {
        primary
    } else {
        paths.conversation_transcript_full_path(conv_id)
    };
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(&path)?;
    let mut entries: Vec<TranscriptEntry> = raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<TranscriptEntry>(l).ok())
        .collect();
    entries.reverse();
    entries.truncate(tail.max(1));
    Ok(entries)
}

pub fn read_transcript_step(
    paths: &BrainPaths,
    conv_id: &str,
    step_index: usize,
) -> CoreResult<Option<TranscriptEntry>> {
    let path = paths.conversation_transcript_full_path(conv_id);
    if !path.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(&path)?;
    for line in raw.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Ok(entry) = serde_json::from_str::<TranscriptEntry>(line) {
            if entry.step_index == step_index {
                return Ok(Some(entry));
            }
        }
    }
    Ok(None)
}

fn next_step_index(full_path: &Path) -> usize {
    let Ok(raw) = fs::read_to_string(full_path) else {
        return 0;
    };
    raw.lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .and_then(|l| serde_json::from_str::<TranscriptEntry>(l).ok())
        .map(|e| e.step_index + 1)
        .unwrap_or(0)
}

fn compact_entry_from(full: &TranscriptEntry) -> TranscriptEntry {
    let mut truncated_fields = Vec::new();
    let content = truncate_if_long(&full.content, "content", &mut truncated_fields);
    let thinking = full
        .thinking
        .as_deref()
        .map(|t| truncate_if_long(t, "thinking", &mut truncated_fields));

    let mut calls_truncated = false;
    let tool_calls = full
        .tool_calls
        .iter()
        .map(|tc| {
            let res = tc.result.as_deref().map(|r| {
                if r.chars().count() > COMPACT_FIELD_CAP {
                    calls_truncated = true;
                    truncate_chars(r, COMPACT_FIELD_CAP)
                } else {
                    r.to_string()
                }
            });
            TranscriptToolCall {
                id: tc.id.clone(),
                name: tc.name.clone(),
                args: tc.args.clone(),
                result: res,
            }
        })
        .collect();
    if calls_truncated {
        truncated_fields.push("tool_calls".to_string());
    }

    TranscriptEntry {
        step_index: full.step_index,
        step_type: full.step_type,
        content,
        thinking,
        tool_calls,
        status: full.status.clone(),
        created_at: full.created_at.clone(),
        truncated_fields,
    }
}

fn truncate_if_long(s: &str, field: &str, truncated: &mut Vec<String>) -> String {
    if s.chars().count() > COMPACT_FIELD_CAP {
        truncated.push(field.to_string());
        truncate_chars(s, COMPACT_FIELD_CAP)
    } else {
        s.to_string()
    }
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let head: String = s.chars().take(max_chars).collect();
    format!("{head}... [truncated]")
}

fn append_jsonl_line(path: &Path, entry: &TranscriptEntry) -> CoreResult<()> {
    let mut line = serde_json::to_string(entry)?;
    line.push('\n');
    let mut opts = OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(path)?;
    file.write_all(line.as_bytes())?;
    set_file_0600(path)?;
    Ok(())
}
