use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionMode {
    #[serde(alias = "default", alias = "request_review")]
    Secure,
    Turbo,
}

impl PermissionMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Secure => "secure",
            Self::Turbo => "turbo",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "secure" | "default" | "request_review" => Some(Self::Secure),
            "turbo" => Some(Self::Turbo),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceRecord {
    pub id: String,
    pub name: String,
    pub root_path: String,
    pub git_common_dir: Option<String>,
    pub is_worktree: bool,
    pub permission_mode: Option<PermissionMode>,
    #[serde(default)]
    pub hooks_trusted: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllowedDirRecord {
    pub id: String,
    pub workspace_id: String,
    pub canonical_path: String,
    pub added_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionMode {
    Normal,
    ReconstructionLocked,
    ReconstructionAwaitingConfirm,
}

impl SessionMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::ReconstructionLocked => "reconstruction_locked",
            Self::ReconstructionAwaitingConfirm => "reconstruction_awaiting_confirm",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "reconstruction_locked" => Self::ReconstructionLocked,
            "reconstruction_awaiting_confirm" => Self::ReconstructionAwaitingConfirm,
            _ => Self::Normal,
        }
    }

    pub fn is_locked(&self) -> bool {
        !matches!(self, Self::Normal)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalStatus {
    #[default]
    Inactive,
    Active,
    Paused,
    Completed,
    Cancelled,
}

impl GoalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Inactive => "inactive", Self::Active => "active",
            Self::Paused => "paused", Self::Completed => "completed", Self::Cancelled => "cancelled",
        }
    }
    pub fn parse(s: &str) -> Self {
        match s {
            "active" => Self::Active, "paused" => Self::Paused,
            "completed" => Self::Completed, "cancelled" => Self::Cancelled, _ => Self::Inactive,
        }
    }
    pub fn is_active(&self) -> bool { matches!(self, Self::Active) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanMode {
    #[default]
    Inactive,
    Locked,
    AwaitingProceed,
}

impl PlanMode {
    pub fn as_str(&self) -> &'static str {
        match self { Self::Inactive => "inactive", Self::Locked => "locked", Self::AwaitingProceed => "awaiting_proceed" }
    }
    pub fn parse(s: &str) -> Self {
        match s { "locked" => Self::Locked, "awaiting_proceed" => Self::AwaitingProceed, _ => Self::Inactive }
    }
    pub fn is_locked(&self) -> bool { matches!(self, Self::Locked) }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationRecord {
    pub id: String,
    pub workspace_id: String,
    pub title: String,
    pub model_id: Option<String>,
    pub turn_count: i64,
    pub tool_call_count: i64,
    pub last_story_write_tool_count: i64,
    pub last_reflect_tool_count: i64,
    pub session_mode: SessionMode,
    pub session_intent: Option<String>,
    #[serde(default)]
    pub goal_status: GoalStatus,
    pub goal_prompt: Option<String>,
    #[serde(default)]
    pub goal_continuations: i64,
    pub goal_started_at: Option<String>,
    #[serde(default)]
    pub plan_mode: PlanMode,
    #[serde(default)]
    pub reasoning_effort: ReasoningEffort,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceConversationsGroup {
    pub workspace_id: String,
    pub conversations: Vec<ConversationRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageRecord {
    pub id: String,
    pub conversation_id: String,
    pub seq: i64,
    pub role: String,
    pub content: String,
    pub reasoning: Option<String>,
    pub reasoning_details_json: Option<String>,
    pub tool_calls_json: Option<String>,
    pub tool_call_id: Option<String>,
    pub prompt_tokens: Option<i64>,
    pub completion_tokens: Option<i64>,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRunRecord {
    pub id: String,
    pub conversation_id: String,
    pub message_id: String,
    pub provider_call_id: String,
    pub call_index: i64,
    pub tool_name: String,
    pub tool_summary: String,
    pub args_json: String,
    pub result_json: Option<String>,
    pub gate_decision: String,
    pub status: String,
    pub duration_ms: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompactionCheckpointRecord {
    pub id: String,
    pub conversation_id: String,
    pub up_to_message_id: String,
    pub up_to_seq: i64,
    pub summary_markdown: String,
    pub token_estimate: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    #[default]
    General,
    TaskList,
    Walkthrough,
    Plan,
}

impl ArtifactKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::General => "general",
            Self::TaskList => "task_list",
            Self::Walkthrough => "walkthrough",
            Self::Plan => "plan",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "general" => Some(Self::General),
            "task_list" => Some(Self::TaskList),
            "walkthrough" => Some(Self::Walkthrough),
            "plan" => Some(Self::Plan),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRecord {
    pub id: String,
    pub conversation_id: String,
    pub filename: String,
    pub title: String,
    pub summary: String,
    pub relative_path: String,
    #[serde(default)]
    pub artifact_kind: ArtifactKind,
    #[serde(default)]
    pub push_to_user: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceArtifactSummary {
    pub artifact_id: String,
    pub conversation_id: String,
    pub conversation_title: String,
    pub filename: String,
    pub title: String,
    pub summary: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionRuleRecord {
    pub id: String,
    pub workspace_id: String,
    pub rule_type: String,
    pub pattern: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrainTier {
    Story,
    Promoted,
}

impl BrainTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Story => "story",
            Self::Promoted => "promoted",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "story" => Some(Self::Story),
            "promoted" => Some(Self::Promoted),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrainEntryStatus {
    Open,
    Verified,
}

impl BrainEntryStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Verified => "verified",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "open" => Some(Self::Open),
            "verified" => Some(Self::Verified),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainEntryRecord {
    pub id: String,
    pub tier: BrainTier,
    pub workspace_id: Option<String>,
    pub conversation_id: Option<String>,
    pub status: BrainEntryStatus,
    pub summary: String,
    pub content: String,
    pub source_project: Option<String>,
    pub source_entry_id: Option<String>,
    pub artifact_refs: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    pub last_verified_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainFileStateRecord {
    pub target_key: String,
    pub dirty: bool,
    pub last_hash: String,
    pub rendered_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NudgeCadenceType {
    Turns,
    ToolCalls,
}

impl NudgeCadenceType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Turns => "turns",
            Self::ToolCalls => "tool_calls",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "turns" => Some(Self::Turns),
            "tool_calls" => Some(Self::ToolCalls),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomNudgeRecord {
    pub id: String,
    pub workspace_id: Option<String>,
    pub name: String,
    pub prompt: String,
    pub cadence_type: NudgeCadenceType,
    pub cadence_value: i64,
    pub enabled: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClassifierMode {
    Auto,
    #[default]
    Manual,
}

impl ClassifierMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "auto" => Some(Self::Auto),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClassifierConditionRecord {
    pub id: String,
    pub workspace_id: Option<String>,
    pub tool_matcher: String,
    pub condition_kind: String,
    pub pattern: String,
    pub action: String,
    pub description: String,
    pub created_at: String,
}

fn default_goal_cap() -> u32 {
    25
}

pub use crate::brain::dreamer::{DreamTriggerMode, DreamerConfig};
pub use crate::gate::classifier::{ClassifierAutoBehavior, PlanReviewPolicy};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ReasoningEffort {
    Default,
    Off,
    #[default]
    Low,
    Medium,
    High,
}

impl ReasoningEffort {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Off => "off",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s {
            "default" => Self::Default,
            "off" => Self::Off,
            "low" => Self::Low,
            "medium" => Self::Medium,
            "high" => Self::High,
            _ => Self::Low,
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_attribution_name() -> String {
    "CrustAgent".to_string()
}

fn default_attribution_email() -> String {
    "372530285+CrustAgent@users.noreply.github.com".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GitAttributionConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_attribution_name")]
    pub author_name: String,
    #[serde(default = "default_attribution_email")]
    pub author_email: String,
    #[serde(default)]
    pub include_model: bool,
    #[serde(default = "default_true")]
    pub two_phase_format: bool,
}

impl Default for GitAttributionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            author_name: default_attribution_name(),
            author_email: default_attribution_email(),
            include_model: false,
            two_phase_format: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub default_model_id: Option<String>,
    pub global_permission_mode: PermissionMode,
    pub compaction_threshold_pct: u8,
    pub favorite_model_ids: Vec<String>,
    #[serde(default)]
    pub classifier_mode: ClassifierMode,
    #[serde(default)]
    pub classifier_auto_behavior: ClassifierAutoBehavior,
    #[serde(default)]
    pub classifier_model_id: Option<String>,
    #[serde(default)]
    pub classifier_policy_prompt: Option<String>,
    #[serde(default)]
    pub plan_review_policy: PlanReviewPolicy,
    #[serde(default = "default_goal_cap")]
    pub max_goal_continuations: u32,
    #[serde(default)]
    pub dreamer: DreamerConfig,
    #[serde(default)]
    pub decision_model_enabled: bool,
    #[serde(default)]
    pub decision_model_id: Option<String>,
    #[serde(default)]
    pub reasoning_effort: ReasoningEffort,
    #[serde(default)]
    pub git_attribution: GitAttributionConfig,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            default_model_id: None,
            global_permission_mode: PermissionMode::Secure,
            compaction_threshold_pct: 78,
            favorite_model_ids: Vec::new(),
            classifier_mode: ClassifierMode::Manual,
            classifier_auto_behavior: ClassifierAutoBehavior::AdvisoryOnly,
            classifier_model_id: None,
            classifier_policy_prompt: None,
            plan_review_policy: PlanReviewPolicy::AlwaysAsk,
            max_goal_continuations: default_goal_cap(),
            dreamer: DreamerConfig::default(),
            decision_model_enabled: false,
            decision_model_id: None,
            reasoning_effort: ReasoningEffort::Low,
            git_attribution: GitAttributionConfig::default(),
        }
    }
}
