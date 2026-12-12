use serde_json::{json, Value};

use crate::brain::db::BrainDb;
use crate::brain::session_story::update_session_story_sections;
use crate::brain::story::{BrainService, ReflectUpdate};
use crate::brain::types::{BrainEntryStatus, BrainTier};
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};

pub async fn exec_story_append(
    brain: &BrainService,
    workspace_id: &str,
    conversation_id: &str,
    args: &Value,
) -> CoreResult<Value> {
    let summary = req_str(args, "summary")?;
    let content = req_str(args, "content")?;
    let status = args
        .get("status")
        .and_then(Value::as_str)
        .and_then(BrainEntryStatus::parse)
        .unwrap_or(BrainEntryStatus::Open);
    let artifact_refs: Vec<String> = args
        .get("artifact_refs")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();

    let rec = brain
        .append_story(
            workspace_id,
            Some(conversation_id),
            summary,
            content,
            status,
            &artifact_refs,
        )
        .await?;
    Ok(json!({
        "id": rec.id,
        "status": rec.status,
        "summary": rec.summary,
        "conversation_id": rec.conversation_id,
        "artifact_refs": rec.artifact_refs,
        "created_at": rec.created_at,
        "updated_at": rec.updated_at,
        "message": "Appended timestamped entry to session story.md and project brain"
    }))
}

pub async fn exec_story_reflect(
    brain: &BrainService,
    workspace_id: &str,
    args: &Value,
) -> CoreResult<Value> {
    let mut updates = Vec::new();
    if let Some(arr) = args.get("updates").and_then(Value::as_array) {
        for item in arr {
            let id = req_str(item, "id")?.to_string();
            let summary = item.get("summary").and_then(Value::as_str).map(str::to_string);
            let content = item.get("content").and_then(Value::as_str).map(str::to_string);
            let status = item
                .get("status")
                .and_then(Value::as_str)
                .and_then(BrainEntryStatus::parse);
            updates.push(ReflectUpdate {
                id,
                summary,
                content,
                status,
            });
        }
    }

    let entries = brain.reflect_story(workspace_id, &updates).await?;
    let items: Vec<Value> = entries
        .iter()
        .map(|e| {
            json!({
                "id": e.id,
                "status": e.status,
                "summary": e.summary,
                "content": e.content,
                "conversation_id": e.conversation_id,
                "artifact_refs": e.artifact_refs,
                "created_at": e.created_at,
                "updated_at": e.updated_at,
                "last_verified_at": e.last_verified_at
            })
        })
        .collect();
    Ok(json!({
        "updated_count": updates.len(),
        "total_entries": items.len(),
        "entries": items
    }))
}

pub fn exec_story_update_sections(
    db: &BrainDb,
    paths: &BrainPaths,
    workspace_id: &str,
    conversation_id: &str,
    args: &Value,
) -> CoreResult<Value> {
    let ws = db.get_workspace(workspace_id)?;
    let conv = db.get_conversation(conversation_id)?;
    let user = args.get("user").and_then(Value::as_str);
    let goal = args.get("goal").and_then(Value::as_str);
    let trajectory = args.get("trajectory").and_then(Value::as_str);
    let open_threads = args.get("open_threads").and_then(Value::as_str);

    let updated = update_session_story_sections(
        paths,
        conversation_id,
        &ws.name,
        &conv.created_at,
        user,
        goal,
        trajectory,
        open_threads,
    )?;

    Ok(json!({
        "conversation_id": conversation_id,
        "story_path": paths.conversation_story_path(conversation_id).display().to_string(),
        "bytes": updated.len(),
        "message": "Updated session story.md sections"
    }))
}

pub async fn exec_brain_promote(
    brain: &BrainService,
    workspace_name: &str,
    args: &Value,
) -> CoreResult<Value> {
    let summary = req_str(args, "summary")?;
    let content = req_str(args, "content")?;
    let existing_id = args.get("existing_promoted_id").and_then(Value::as_str);
    let source_entry_id = args.get("source_story_id").and_then(Value::as_str);

    let rec = brain
        .promote_entry(
            Some(workspace_name),
            source_entry_id,
            existing_id,
            summary,
            content,
        )
        .await?;
    Ok(json!({
        "id": rec.id,
        "summary": rec.summary,
        "created_at": rec.created_at,
        "updated_at": rec.updated_at,
        "last_verified_at": rec.last_verified_at,
        "message": "Promoted durable entry to global/promoted.md"
    }))
}

pub async fn exec_brain_forget(
    brain: &BrainService,
    workspace_id: &str,
    args: &Value,
) -> CoreResult<Value> {
    let entry_id = req_str(args, "entry_id")?;
    let tier_str = args
        .get("tier")
        .and_then(Value::as_str)
        .unwrap_or("story");
    let tier = BrainTier::parse(tier_str).ok_or_else(|| {
        CoreError::Validation(format!("invalid tier '{tier_str}' (expected 'story' or 'promoted')"))
    })?;
    let ws = match tier {
        BrainTier::Story => Some(workspace_id),
        BrainTier::Promoted => None,
    };
    brain.forget_entry(tier, ws, entry_id).await?;
    Ok(json!({
        "deleted_id": entry_id,
        "tier": tier,
        "message": "Permanently hard-deleted entry from Brain and SQLite"
    }))
}

fn req_str<'a>(val: &'a Value, key: &str) -> CoreResult<&'a str> {
    val.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| CoreError::Validation(format!("missing required string field '{key}'")))
}
