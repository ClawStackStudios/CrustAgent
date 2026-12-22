use serde::{Deserialize, Serialize};

use crate::memory::types::{MemoryHit, MemoryRegister, MemoryValence, SourceOrigin};

#[derive(Debug, Clone)]
pub struct StoryEncodeInput {
    pub id: Option<String>,
    pub workspace_id: Option<String>,
    pub conversation_id: Option<String>,
    pub register: MemoryRegister,
    pub source_origin: SourceOrigin,
    pub title: String,
    pub content: String,
    pub salience: i64,
    pub valence: MemoryValence,
    pub script_match: Option<String>,
    pub anchor_path: Option<String>,
    pub now_rfc3339: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DreamPassReport {
    pub heated: usize,
    pub warmed: usize,
    pub cooled: usize,
    pub promotable_ids: Vec<String>,
    pub missing_shaped_ids: Vec<String>,
    pub contradiction_edges: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum WakeDecision {
    Assimilate { target_id: String },
    Accommodate { target_id: String, note: String },
    Parallel { note: String },
    Park { awaiting_condition: String },
    Discard,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum WakeOutcome {
    Woven { state: String },
    Parked { awaiting_condition: String },
    BlockedByPinned { target_id: String },
    Discarded,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum ForgetOutcome {
    Silenced { git_hash: String },
    AlreadySilent,
    Immune { reason: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SilentRecoveryHit {
    pub hit: MemoryHit,
    pub git_hash: Option<String>,
    pub transient: bool,
}
