use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};
use crate::memory::store::MemoryStore;
use crate::memory::types::{
    MemoryNode, MemoryRegister, MemoryTier, MemoryValence, RetrievalState, SourceOrigin,
};

/// Cowan's working-memory focus limit (~3–4 integrated chunks).
pub const DEFAULT_FOCUS_CAPACITY: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FocusSlotStatus {
    Active,
    Completed,
    Superseded,
}

impl FocusSlotStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Completed => "completed",
            Self::Superseded => "superseded",
        }
    }

    fn from_opt_str(raw: Option<&str>) -> Self {
        match raw {
            Some("completed") => Self::Completed,
            Some("superseded") => Self::Superseded,
            _ => Self::Active,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusChunk {
    pub id: String,
    pub label: String,
    pub pointer_or_seed: String,
    pub pinned: bool,
    pub status: FocusSlotStatus,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusUpsertResult {
    pub chunk_id: String,
    pub evicted_id: Option<String>,
}

/// List current active working-memory chunks (`tier = active`, `register = active_context`).
pub fn focus_list(store: &MemoryStore<'_>) -> CoreResult<Vec<FocusChunk>> {
    let mut chunks: Vec<FocusChunk> = store
        .list_nodes()?
        .into_iter()
        .filter(|n| {
            n.tier == MemoryTier::Active
                && n.register == MemoryRegister::ActiveContext
                && n.retrieval_state != RetrievalState::Silent
        })
        .map(|n| FocusChunk {
            id: n.id,
            label: n.title,
            pointer_or_seed: n.content,
            pinned: n.pinned,
            status: FocusSlotStatus::from_opt_str(n.woven_state.as_deref()),
            updated_at: n.last_validated_at,
        })
        .collect();

    chunks.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(chunks)
}

/// Evict a chunk from active working memory into silent state (no proactive interference).
pub fn focus_evict(store: &MemoryStore<'_>, chunk_id: &str) -> CoreResult<bool> {
    let Some(mut node) = store.get_node(chunk_id)? else {
        return Ok(false);
    };
    if node.pinned {
        return Err(CoreError::Conflict(format!(
            "cannot evict pinned focus chunk '{chunk_id}'"
        )));
    }
    node.tier = MemoryTier::Dissolved;
    node.retrieval_state = RetrievalState::Silent;
    store.upsert_node(&node)?;
    Ok(true)
}

/// Upsert a short-term working-memory chunk within `DEFAULT_FOCUS_CAPACITY` (4).
/// When full on a new insert: auto-evicts the oldest non-pinned `Completed` or `Superseded`
/// slot. Fails loud with `CoreError::Conflict` if all 4 slots are actively locked or pinned.
pub fn focus_upsert(
    store: &MemoryStore<'_>,
    chunk: FocusChunk,
) -> CoreResult<FocusUpsertResult> {
    if chunk.label.trim().is_empty() || chunk.pointer_or_seed.trim().is_empty() {
        return Err(CoreError::Validation(
            "focus chunk label and pointer_or_seed must be non-empty".into(),
        ));
    }

    let current = focus_list(store)?;
    let exists_active = current.iter().any(|c| c.id == chunk.id);
    let mut evicted_id = None;

    if !exists_active && current.len() >= DEFAULT_FOCUS_CAPACITY {
        let candidate = current
            .iter()
            .filter(|c| !c.pinned && matches!(c.status, FocusSlotStatus::Completed | FocusSlotStatus::Superseded))
            .min_by(|a, b| a.updated_at.cmp(&b.updated_at));

        let Some(victim) = candidate else {
            return Err(CoreError::Conflict(format!(
                "short-term focus capacity full ({}/{} active or pinned slots); complete or evict a slot first",
                current.len(),
                DEFAULT_FOCUS_CAPACITY
            )));
        };
        let victim_id = victim.id.clone();
        focus_evict(store, &victim_id)?;
        evicted_id = Some(victim_id);
    }

    let node = MemoryNode {
        id: chunk.id.clone(),
        workspace_id: None,
        conversation_id: None,
        tier: MemoryTier::Active,
        register: MemoryRegister::ActiveContext,
        retrieval_state: if chunk.pinned {
            RetrievalState::Permastore
        } else {
            RetrievalState::Hot
        },
        source_origin: SourceOrigin::AgentSelf,
        title: chunk.label,
        content: chunk.pointer_or_seed,
        salience: if chunk.pinned { 3 } else { 2 },
        valence: MemoryValence::Neutral,
        script_match: None,
        weight: if chunk.pinned { 3.0 } else { 1.0 },
        pinned: chunk.pinned,
        woven_state: Some(chunk.status.as_str().to_string()),
        awaiting_condition: None,
        shaped_mechanism: None,
        shaped_breaks_if: None,
        shaped_tax: None,
        relational_signature: None,
        contrast_attempted: None,
        contrast_failed_why: None,
        contrast_resolved_with: None,
        mapping_note: None,
        anchor_path: Some("activeContext.md".into()),
        git_hash: None,
        first_observed_at: chunk.updated_at.clone(),
        last_validated_at: chunk.updated_at,
    };
    store.upsert_node(&node)?;

    Ok(FocusUpsertResult {
        chunk_id: chunk.id,
        evicted_id,
    })
}
