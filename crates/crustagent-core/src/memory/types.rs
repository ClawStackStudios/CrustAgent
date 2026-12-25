use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryTier {
    Active,
    Draft,
    Consolidated,
    Ltm,
    DreamResidue,
    Dissolved,
}

impl MemoryTier {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Draft => "draft",
            Self::Consolidated => "consolidated",
            Self::Ltm => "ltm",
            Self::DreamResidue => "dream_residue",
            Self::Dissolved => "dissolved",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryRegister {
    Story,
    Decision,
    Pattern,
    Learning,
    Constraint,
    DreamLearning,
    ActiveContext,
}

impl MemoryRegister {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Story => "story",
            Self::Decision => "decision",
            Self::Pattern => "pattern",
            Self::Learning => "learning",
            Self::Constraint => "constraint",
            Self::DreamLearning => "dream_learning",
            Self::ActiveContext => "active_context",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetrievalState {
    Permastore,
    Hot,
    Warm,
    Cold,
    Silent,
    Parked,
}

impl RetrievalState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Permastore => "permastore",
            Self::Hot => "hot",
            Self::Warm => "warm",
            Self::Cold => "cold",
            Self::Silent => "silent",
            Self::Parked => "parked",
        }
    }

    pub fn gain(self) -> f64 {
        match self {
            Self::Permastore => 2.5,
            Self::Hot => 2.0,
            Self::Warm => 1.0,
            Self::Cold => 0.35,
            Self::Parked => 0.5,
            Self::Silent => 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceOrigin {
    #[serde(rename = "self")]
    AgentSelf,
    User,
    Collaborative,
}

impl SourceOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AgentSelf => "self",
            Self::User => "user",
            Self::Collaborative => "collaborative",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryValence {
    Positive,
    Negative,
    Mixed,
    Neutral,
}

impl MemoryValence {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Positive => "positive",
            Self::Negative => "negative",
            Self::Mixed => "mixed",
            Self::Neutral => "neutral",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeRelation {
    DerivedFrom,
    Validates,
    Contradicts,
    MergesInto,
    Supersedes,
    RelatesTo,
    Reconsolidates,
    CueFor,
}

impl EdgeRelation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DerivedFrom => "derived_from",
            Self::Validates => "validates",
            Self::Contradicts => "contradicts",
            Self::MergesInto => "merges_into",
            Self::Supersedes => "supersedes",
            Self::RelatesTo => "relates_to",
            Self::Reconsolidates => "reconsolidates",
            Self::CueFor => "cue_for",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryNode {
    pub id: String,
    pub workspace_id: Option<String>,
    pub conversation_id: Option<String>,
    pub tier: MemoryTier,
    pub register: MemoryRegister,
    pub retrieval_state: RetrievalState,
    pub source_origin: SourceOrigin,
    pub title: String,
    pub content: String,
    pub salience: i64,
    pub valence: MemoryValence,
    pub script_match: Option<String>,
    pub weight: f64,
    pub pinned: bool,
    pub woven_state: Option<String>,
    pub awaiting_condition: Option<String>,
    pub shaped_mechanism: Option<String>,
    pub shaped_breaks_if: Option<String>,
    pub shaped_tax: Option<String>,
    pub relational_signature: Option<String>,
    pub contrast_attempted: Option<String>,
    pub contrast_failed_why: Option<String>,
    pub contrast_resolved_with: Option<String>,
    pub mapping_note: Option<String>,
    pub anchor_path: Option<String>,
    pub git_hash: Option<String>,
    pub first_observed_at: String,
    pub last_validated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEdge {
    pub id: String,
    pub from_id: String,
    pub to_id: String,
    pub relation: EdgeRelation,
    pub valid_from: String,
    pub valid_until: Option<String>,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryHit {
    pub id: String,
    pub title: String,
    pub content: String,
    pub tier: String,
    pub register: String,
    pub retrieval_state: String,
    pub weight: f64,
    pub pinned: bool,
    pub anchor_path: Option<String>,
    pub score: f64,
}

/// Decouples Markdown file layout from the SQLite memory engine so both
/// CrustAgent (`~/.crustagent/brain/`) and a future `proactive-dev-ksd`
/// MCP binary (`<workspace>/.agents/brain/`) share identical engine logic.
#[derive(Debug, Clone)]
pub enum BrainLayout {
    CrustAgent { brain_root: PathBuf },
    AgentsDir { brain_root: PathBuf },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexStats {
    pub files_read: usize,
    pub nodes_indexed: usize,
    pub silent_nodes_indexed: usize,
}
