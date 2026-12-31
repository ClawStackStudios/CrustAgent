use serde_json::{json, Value};

use crate::brain::db::BrainDb;
use crate::error::{CoreError, CoreResult};
use crate::memory::MemoryStore;

/// Read-only FTS5 lexical search over non-silent `memory_nodes` (excludes dissolved/silent items).
pub fn exec_memory_search(db: &BrainDb, args: &Value) -> CoreResult<Value> {
    let query = args
        .get("query")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| CoreError::Validation("missing required 'query'".into()))?;
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .map(|n| (n as usize).clamp(1, 30))
        .unwrap_or(10);

    let hits = db.with_conn(|conn| {
        let store = MemoryStore::new(conn);
        store.search_fts(query, limit)
    })?;

    Ok(json!({
        "query": query,
        "count": hits.len(),
        "hits": hits
    }))
}

/// Fetch a single `memory_nodes` record by exact `node_id` (including provenance, shaped, and contrast fields).
pub fn exec_memory_get(db: &BrainDb, args: &Value) -> CoreResult<Value> {
    let node_id = args
        .get("node_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| CoreError::Validation("missing required 'node_id'".into()))?;

    let node = db.with_conn(|conn| {
        let store = MemoryStore::new(conn);
        store.get_node(node_id)
    })?;

    match node {
        Some(n) => Ok(json!({
            "found": true,
            "node": n
        })),
        None => Ok(json!({
            "found": false,
            "node_id": node_id
        })),
    }
}

/// Returns `true` if `web_fetch` or `web_search` ran since the most recent `user` message
/// in this conversation (mirrors OpenClaw's turn-level web-taint propagation).
pub fn is_current_turn_web_tainted(db: &BrainDb, conversation_id: &str) -> bool {
    let Ok(msgs) = db.list_messages(conversation_id, None) else {
        return false;
    };
    let last_user_id_pos = msgs.iter().rposition(|m| m.role == "user").unwrap_or(0);
    let turn_msg_ids: std::collections::HashSet<&str> = msgs[last_user_id_pos..]
        .iter()
        .map(|m| m.id.as_str())
        .collect();
    let Ok(runs) = db.list_tool_runs(conversation_id) else {
        return false;
    };
    runs.iter().any(|r| {
        turn_msg_ids.contains(r.message_id.as_str())
            && matches!(r.tool_name.as_str(), "web_fetch" | "web_search")
            && r.status != "denied"
    })
}

pub const MEMORY_INDEX_MAX_CHARS: usize = 1_500;

/// Build a tiny, labels-only standing index of non-silent `memory_nodes` (zero bodies,
/// zero `silent`/`dissolved` entries). Shared by `messages[0]` (recognition over recall)
/// and the Gephyros slow-lane Socratic conscience (grounding nudges in known past scars).
pub fn render_memory_index(db: &BrainDb, workspace_id: Option<&str>, max_chars: usize) -> String {
    if max_chars < 80 {
        return String::new();
    }
    let nodes = db
        .with_conn(|conn| {
            let store = MemoryStore::new(conn);
            store.list_nodes()
        })
        .unwrap_or_default();

    let mut ranked: Vec<_> = nodes
        .into_iter()
        .filter(|n| n.retrieval_state.as_str() != "silent")
        .filter(|n| match workspace_id {
            Some(ws) => n.workspace_id.is_none() || n.workspace_id.as_deref() == Some(ws),
            None => true,
        })
        .collect();
    if ranked.is_empty() {
        return String::new();
    }

    ranked.sort_by(|a, b| {
        let score_a = a.retrieval_state.gain() * (1.0 + a.weight.max(0.0).ln_1p());
        let score_b = b.retrieval_state.gain() * (1.0 + b.weight.max(0.0).ln_1p());
        score_b
            .total_cmp(&score_a)
            .then_with(|| b.last_validated_at.cmp(&a.last_validated_at))
            .then_with(|| a.id.cmp(&b.id))
    });

    let mut out = String::from(
        "## Indexed Memory (Labels Only — call `memory_get(node_id)` for details)\n",
    );
    let mut omitted = 0usize;
    let footer_reserve = 72usize;

    for node in ranked {
        let clean_title: String = node
            .title
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .take(80)
            .collect();
        let sig = node
            .relational_signature
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| format!(" ({s})"))
            .unwrap_or_default();
        let line = format!(
            "- `{}` [{}] {}{}\n",
            node.id,
            node.register.as_str(),
            clean_title.trim(),
            sig
        );
        if out.chars().count() + line.chars().count() + footer_reserve > max_chars {
            omitted += 1;
            continue;
        }
        out.push_str(&line);
    }

    if omitted > 0 {
        out.push_str(&format!(
            "_({omitted} more node(s) omitted — call `memory_search(query)` to look them up.)_"
        ));
    }
    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{
        MemoryNode, MemoryRegister, MemoryTier, MemoryValence, RetrievalState, SourceOrigin,
    };

    #[test]
    fn memory_search_and_get_return_non_silent_nodes_with_provenance() {
        let db = BrainDb::open_in_memory().unwrap();
        let node = MemoryNode {
            id: "mem-1".into(),
            workspace_id: None,
            conversation_id: None,
            tier: MemoryTier::Ltm,
            register: MemoryRegister::Pattern,
            retrieval_state: RetrievalState::Hot,
            source_origin: SourceOrigin::AgentSelf,
            title: "Portal Context Menu".into(),
            content: "Render sidebar menus via createPortal to escape overflow clipping.".into(),
            salience: 3,
            valence: MemoryValence::Mixed,
            script_match: None,
            weight: 3.0,
            pinned: false,
            woven_state: None,
            awaiting_condition: None,
            shaped_mechanism: Some("Escapes scroll container clipping.".into()),
            shaped_breaks_if: None,
            shaped_tax: None,
            relational_signature: Some("absolute-dropdown-clipped-by-overflow-scroll".into()),
            contrast_attempted: None,
            contrast_failed_why: None,
            contrast_resolved_with: None,
            mapping_note: None,
            anchor_path: Some("long-term/patterns.md".into()),
            git_hash: None,
            first_observed_at: "2026-12-26T00:00:00Z".into(),
            last_validated_at: "2026-12-26T00:00:00Z".into(),
        };
        db.with_conn(|conn| {
            let store = MemoryStore::new(conn);
            store.upsert_node(&node)
        })
        .unwrap();

        let search_out = exec_memory_search(&db, &json!({ "query": "createPortal" })).unwrap();
        assert_eq!(search_out["count"], 1);
        assert_eq!(search_out["hits"][0]["id"], "mem-1");

        let get_out = exec_memory_get(&db, &json!({ "node_id": "mem-1" })).unwrap();
        assert_eq!(get_out["found"], true);
        assert_eq!(get_out["node"]["relational_signature"], "absolute-dropdown-clipped-by-overflow-scroll");

        let missing = exec_memory_get(&db, &json!({ "node_id": "nope" })).unwrap();
        assert_eq!(missing["found"], false);

        let index = render_memory_index(&db, None, MEMORY_INDEX_MAX_CHARS);
        assert!(index.contains("mem-1"));
        assert!(index.contains("[pattern]"));
        assert!(index.contains("Portal Context Menu"));
        assert!(index.contains("absolute-dropdown-clipped-by-overflow-scroll"));
        assert!(!index.contains("createPortal to escape overflow clipping"));
    }

    #[test]
    fn render_memory_index_excludes_silent_and_empty_returns_empty() {
        let db = BrainDb::open_in_memory().unwrap();
        assert_eq!(render_memory_index(&db, None, MEMORY_INDEX_MAX_CHARS), "");

        let silent = MemoryNode {
            id: "mem-silent".into(),
            workspace_id: None,
            conversation_id: None,
            tier: MemoryTier::Dissolved,
            register: MemoryRegister::Learning,
            retrieval_state: RetrievalState::Silent,
            source_origin: SourceOrigin::AgentSelf,
            title: "Should Never Appear".into(),
            content: "Hidden body".into(),
            salience: 1,
            valence: MemoryValence::Neutral,
            script_match: None,
            weight: 10.0,
            pinned: false,
            woven_state: None,
            awaiting_condition: None,
            shaped_mechanism: None,
            shaped_breaks_if: None,
            shaped_tax: None,
            relational_signature: None,
            contrast_attempted: None,
            contrast_failed_why: None,
            contrast_resolved_with: None,
            mapping_note: None,
            anchor_path: None,
            git_hash: None,
            first_observed_at: "2026-12-01T00:00:00Z".into(),
            last_validated_at: "2026-12-01T00:00:00Z".into(),
        };
        db.with_conn(|conn| MemoryStore::new(conn).upsert_node(&silent))
            .unwrap();
        assert_eq!(render_memory_index(&db, None, MEMORY_INDEX_MAX_CHARS), "");
    }
}
