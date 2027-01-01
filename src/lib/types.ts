export type PermissionMode = 'secure' | 'turbo';
export type ClassifierAutoBehavior = 'advisory_only' | 'active_guard';
export type PlanReviewPolicy = 'always_ask' | 'auto_proceed';
export type SessionMode =
  | 'normal'
  | 'reconstruction_locked'
  | 'reconstruction_awaiting_confirm';
export type BrainTier = 'story' | 'promoted';
export type BrainEntryStatus = 'open' | 'verified';
export type NudgeCadenceType = 'turns' | 'tool_calls';
export type GateReason =
  | 'secure_command'
  | 'secure_write'
  | 'outside_boundary'
  | 'safety_floor'
  | 'protected_git_internal'
  | 'protected_customization'
  | 'web_fetch';

export type WebRuleAction = 'allow' | 'deny';

export interface WebPermissionRuleRecord {
  id: string;
  workspace_id: string | null;
  action: WebRuleAction;
  pattern: string;
  created_at: string;
}

export interface IpcError {
  code: string;
  message: string;
  retryable: boolean;
  retry_after_secs?: number | null;
}

export interface AppInfo {
  name: string;
  version: string;
  license: string;
  brain_dir: string;
  platform: string;
}

export type VaultUnlockMode = 'passphrase' | 'auto_local';

export interface ApiKeyStatus {
  configured: boolean;
  locked: boolean;
  masked_tail: string | null;
  backend:
    | 'os_keyring'
    | 'encrypted_vault_passphrase'
    | 'encrypted_vault_auto'
    | 'in_memory'
    | 'unavailable';
  os_keyring_available: boolean;
  diagnostic: string | null;
}

export interface ModelInfo {
  id: string;
  name: string;
  context_length: number;
  max_completion_tokens: number | null;
  supports_tools: boolean;
  supports_reasoning: boolean;
  prompt_price_per_m: number | null;
  completion_price_per_m: number | null;
  is_free: boolean;
}

export interface ModelTestResult {
  ok: boolean;
  model_id: string;
  latency_ms: number;
  detail: string;
}

export type ClassifierMode = 'auto' | 'manual';
export type ReasoningEffort = 'default' | 'off' | 'low' | 'medium' | 'high';
export type ArtifactKind = 'general' | 'task_list' | 'walkthrough' | 'plan';
export type GoalStatus = 'inactive' | 'active' | 'paused' | 'completed' | 'cancelled';
export type PlanMode = 'inactive' | 'locked' | 'awaiting_proceed';

export type DreamTriggerMode = 'manual' | 'on_idle' | 'on_session_close';

export interface DreamerConfig {
  trigger_mode: DreamTriggerMode;
  idle_minutes: number;
  cooldown_minutes: number;
  dreamer_model_id: string | null;
  include_all_workspaces: boolean;
  max_sessions_per_dream: number;
  include_tool_telemetry: boolean;
  propose_promotions: boolean;
  propose_merges: boolean;
  propose_forgets: boolean;
  propose_whitelist_rules: boolean;
  custom_focus_prompt: string | null;
}

export type DreamProposalStatus = 'pending' | 'applied' | 'dismissed';

export type DreamProposal = {
  id: string;
  status: DreamProposalStatus;
  confidence: string;
  evidence: string[];
} & (
  | {
      kind: 'promote_habit';
      workspace_id: string;
      workspace_name: string;
      source_entry_id: string | null;
      summary: string;
      content: string;
      evidence_count: number;
    }
  | {
      kind: 'merge_or_update_story';
      workspace_id: string;
      entry_id: string;
      new_summary: string;
      new_content: string;
      reason: string;
    }
  | {
      kind: 'forget_stale';
      tier: BrainTier;
      workspace_id: string | null;
      entry_id: string;
      reason: string;
    }
  | {
      kind: 'suggest_whitelist_rule';
      workspace_id: string;
      tool_matcher: string;
      condition_kind: string;
      pattern: string;
      description: string;
    }
);

export interface DreamReport {
  id: string;
  created_at: string;
  model_id: string;
  workspaces_scanned: number;
  sessions_scanned: number;
  dream_log: string;
  proposals: DreamProposal[];
}

export interface GitAttributionConfig {
  enabled: boolean;
  author_name: string;
  author_email: string;
  include_model: boolean;
  two_phase_format: boolean;
}

export interface AppSettings {
  default_model_id: string | null;
  global_permission_mode: PermissionMode;
  compaction_threshold_pct: number;
  favorite_model_ids: string[];
  classifier_mode?: ClassifierMode;
  classifier_auto_behavior?: ClassifierAutoBehavior;
  classifier_model_id?: string | null;
  classifier_policy_prompt?: string | null;
  plan_review_policy?: PlanReviewPolicy;
  max_goal_continuations?: number;
  dreamer?: DreamerConfig;
  decision_model_enabled?: boolean;
  decision_model_id?: string | null;
  reasoning_effort?: ReasoningEffort;
  git_attribution?: GitAttributionConfig;
}

export interface BuiltinNudgeDescriptor {
  key: string;
  name: string;
  cadence_description: string;
  description: string;
}

export interface CustomNudgeRecord {
  id: string;
  workspace_id: string | null;
  name: string;
  prompt: string;
  cadence_type: NudgeCadenceType;
  cadence_value: number;
  enabled: boolean;
  created_at: string;
}

export interface NudgesPayload {
  builtin: BuiltinNudgeDescriptor[];
  custom: CustomNudgeRecord[];
}

export interface WorkspaceSummary {
  id: string;
  name: string;
  root_path: string;
  git_branch: string | null;
  git_common_dir: string | null;
  is_worktree: boolean;
  is_global?: boolean;
  permission_mode_override: PermissionMode | null;
  effective_permission_mode: PermissionMode;
  allowed_dirs_count: number;
}

export interface AllowedDirRecord {
  id: string;
  workspace_id: string;
  canonical_path: string;
  added_at: string;
}

export interface PermissionRuleRecord {
  id: string;
  workspace_id: string;
  rule_type: string;
  pattern: string;
  created_at: string;
}

export interface WorkspaceSettingsPayload {
  workspace_id: string;
  permission_mode_override: PermissionMode | null;
  hooks_trusted?: boolean;
  allowed_dirs: AllowedDirRecord[];
  prefix_rules: PermissionRuleRecord[];
}

export interface ConversationRecord {
  id: string;
  workspace_id: string;
  title: string;
  model_id: string | null;
  turn_count: number;
  tool_call_count: number;
  last_story_write_tool_count: number;
  last_reflect_tool_count: number;
  session_mode: SessionMode;
  session_intent: string | null;
  goal_status?: GoalStatus;
  goal_prompt?: string | null;
  goal_continuations?: number;
  goal_started_at?: string | null;
  plan_mode?: PlanMode;
  reasoning_effort?: ReasoningEffort;
  created_at: string;
  updated_at: string;
}

export interface ConversationSummary {
  record: ConversationRecord;
  has_active_turn: boolean;
  pending_gate_count: number;
}

export interface MessageRecord {
  id: string;
  conversation_id: string;
  seq: number;
  role: string;
  content: string;
  reasoning: string | null;
  tool_calls_json: string | null;
  tool_call_id: string | null;
  prompt_tokens: number | null;
  completion_tokens: number | null;
  status: string;
  created_at: string;
}

export interface ToolRunRecord {
  id: string;
  conversation_id: string;
  message_id: string;
  provider_call_id: string;
  call_index: number;
  tool_name: string;
  tool_summary: string;
  args_json: string;
  result_json: string | null;
  gate_decision: string;
  status: string;
  duration_ms: number | null;
  created_at: string;
}

export interface CompactionCheckpointRecord {
  id: string;
  conversation_id: string;
  up_to_message_id: string;
  up_to_seq: number;
  summary_markdown: string;
  token_estimate: number;
  created_at: string;
}

export interface ArtifactRecord {
  id: string;
  conversation_id: string;
  filename: string;
  title: string;
  summary: string;
  relative_path: string;
  artifact_kind?: ArtifactKind;
  push_to_user?: boolean;
  created_at: string;
  updated_at: string;
}

export interface WorkspaceArtifactSummary {
  artifact_id: string;
  conversation_id: string;
  conversation_title: string;
  filename: string;
  title: string;
  summary: string;
  created_at: string;
  updated_at: string;
}

export interface SkillSummary {
  name: string;
  scope: string;
  description: string;
  argument_hint: string | null;
  disable_model_invocation: boolean;
  path: string;
}

export interface ClassifierConditionRecord {
  id: string;
  workspace_id: string | null;
  tool_matcher: string;
  condition_kind: string;
  pattern: string;
  action: 'allow' | 'deny' | string;
  description: string;
  created_at: string;
}

export interface WorkspaceConversationsGroup {
  workspace_id: string;
  conversations: ConversationSummary[];
}

export interface SlashCommandItem {
  name: string;
  category: 'builtin' | 'workflow' | 'skill' | 'plugin';
  description: string;
  argument_hint: string | null;
  source: string | null;
}

export interface CustomizationsOverview {
  rules: Array<{
    name: string;
    scope: string;
    trigger: string;
    globs: string[];
    description: string;
    bytes: number;
    estimated_tokens: number;
    demoted: boolean;
    path: string;
  }>;
  rule_total_tokens: number;
  rule_token_cap: number;
  workflows: Array<{
    name: string;
    scope: string;
    description: string;
    has_turbo: boolean;
    path: string;
  }>;
  skills: SkillSummary[];
  plugins: Array<{
    name: string;
    display_name: string;
    version: string;
    description: string;
    scope: string;
    enabled: boolean;
    allow_hooks?: boolean;
    suggested_prompts: string[];
    ignored_hook_paths: string[];
    root_path: string;
  }>;
  hooks: Array<{
    name: string;
    scope: string;
    layer?: string;
    event: string;
    hook_type: string;
    matcher: string | null;
    decision?: string | null;
    path: string | null;
    source_path?: string;
    enabled: boolean;
    can_toggle: boolean;
  }>;
  hooks_trusted: boolean;
}

export interface ArtifactLineComment {
  id: string;
  artifactId: string;
  filename: string;
  lineNumber: number;
  lineText: string;
  comment: string;
}

export interface GitDiffFile {
  path: string;
  old_path: string | null;
  status: string;
  staged: boolean;
  unstaged: boolean;
  additions: number;
  deletions: number;
  is_binary: boolean;
  diff: string;
}

export interface WorkspaceGitDiff {
  is_git_repo: boolean;
  branch: string | null;
  truncated: boolean;
  total_additions: number;
  total_deletions: number;
  files: GitDiffFile[];
}

export interface ArtifactContentPayload {
  record: ArtifactRecord;
  content: string;
}

export interface BrainEntryRecord {
  id: string;
  tier: BrainTier;
  workspace_id: string | null;
  conversation_id: string | null;
  status: BrainEntryStatus;
  summary: string;
  content: string;
  source_project: string | null;
  source_entry_id: string | null;
  artifact_refs: string[];
  created_at: string;
  updated_at: string;
  last_verified_at: string | null;
}

export interface BrainSnapshot {
  workspace_id: string;
  story_markdown: string;
  promoted_markdown: string;
  story_entries: BrainEntryRecord[];
  promoted_entries: BrainEntryRecord[];
}

export interface GatePromptSpec {
  tool_name: string;
  tool_summary: string;
  reason: GateReason;
  reason_detail: string;
  target_display: string;
  allow_prefix_option: boolean;
  suggested_prefix: string | null;
  allow_site_options: boolean;
  suggested_site: string | null;
}

export interface PendingGateSnapshot {
  gate_id: string;
  conversation_id: string;
  turn_id: string;
  tool_run_id: string;
  spec: GatePromptSpec;
}

export type GateDecision =
  | { kind: 'allow_once' }
  | { kind: 'always_allow_prefix'; prefix: string }
  | { kind: 'always_allow_site'; pattern: string }
  | { kind: 'always_deny_site'; pattern: string }
  | {
      kind: 'save_condition';
      tool_matcher: string;
      condition_kind: string;
      pattern: string;
      action: string;
      description: string;
      session_only: boolean;
    }
  | { kind: 'deny_with_guidance'; guidance: string }
  | { kind: 'deny'; reason: string | null };

export interface ActiveTurnSnapshot {
  turn_id: string;
  model_id: string;
  last_seq: number;
  reasoning: string;
  text: string;
}

export interface ConversationDetail {
  conversation: ConversationRecord;
  messages: MessageRecord[];
  tool_runs: ToolRunRecord[];
  latest_checkpoint: CompactionCheckpointRecord | null;
  artifacts: ArtifactRecord[];
  pending_gates: PendingGateSnapshot[];
  active_turn: ActiveTurnSnapshot | null;
  context_limit: number;
}

export interface TokenUsage {
  prompt_tokens: number;
  completion_tokens: number;
  total_tokens: number;
  reasoning_tokens?: number | null;
}

export type HarnessEvent =
  | { type: 'session_mode_changed'; conversation_id: string; session_mode: SessionMode; session_intent: string | null }
  | { type: 'goal_state_changed'; conversation_id: string; goal_status: GoalStatus; goal_prompt: string | null; goal_continuations: number; goal_started_at: string | null }
  | { type: 'plan_mode_changed'; conversation_id: string; plan_mode: PlanMode }
  | { type: 'turn_started'; conversation_id: string; turn_id: string; seq: number; model_id: string; started_at: string }
  | { type: 'reasoning_delta'; conversation_id: string; turn_id: string; seq: number; delta: string }
  | { type: 'text_delta'; conversation_id: string; turn_id: string; seq: number; delta: string }
  | { type: 'tool_call_started'; conversation_id: string; turn_id: string; seq: number; tool_run_id: string; tool_name: string; tool_summary: string; tool_action: string; args_preview_json: string }
  | { type: 'tool_call_output_delta'; conversation_id: string; turn_id: string; seq: number; tool_run_id: string; chunk: string }
  | { type: 'gate_requested'; conversation_id: string; turn_id: string; seq: number; gate_id: string; tool_run_id: string; tool_name: string; tool_summary: string; reason: GateReason; reason_detail: string; target_display: string; suggested_prefix: string | null; allow_prefix_option: boolean; suggested_site: string | null; allow_site_options: boolean }
  | { type: 'gate_resolved'; conversation_id: string; turn_id: string; seq: number; gate_id: string; decision: GateDecision; saved_prefix: string | null }
  | { type: 'question_requested'; conversation_id: string; turn_id: string; seq: number; question_id: string; tool_run_id: string; questions: import('../state/useQuestionsStore').QuestionItem[] }
  | { type: 'question_resolved'; conversation_id: string; turn_id: string; seq: number; question_id: string; skipped_all: boolean }
  | { type: 'terminal_task_updated'; task: import('../state/useTerminalTasksStore').TaskSnapshot }
  | { type: 'terminal_task_chunk'; task_id: string; chunk: string }
  | { type: 'pty_output'; pty_id: string; data_b64: string }
  | { type: 'pty_exited'; pty_id: string; exit_code: number | null }
  | { type: 'steps_updated'; conversation_id: string; turn_id: string; seq: number; steps: import('../state/useStepsStore').StepItem[] }
  | { type: 'tool_call_finished'; conversation_id: string; turn_id: string; seq: number; tool_run_id: string; status: string; result_json: string; duration_ms: number }
  | { type: 'nudge_injected'; conversation_id: string; turn_id: string; seq: number; nudge_kind: string; nudge_names: string[]; summary: string }
  | { type: 'artifact_updated'; conversation_id: string; artifact: ArtifactRecord }
  | { type: 'brain_updated'; workspace_id: string; scope: string }
  | { type: 'agent_edits_updated'; conversation_id: string }
  | { type: 'compaction_started'; conversation_id: string; trigger: string; stage: string }
  | { type: 'compaction_completed'; conversation_id: string; checkpoint: CompactionCheckpointRecord; new_token_estimate: number }
  | { type: 'usage_updated'; conversation_id: string; turn_id: string; seq: number; prompt_tokens: number; completion_tokens: number; total_tokens: number; context_limit: number; is_estimate: boolean }
  | { type: 'turn_completed'; conversation_id: string; turn_id: string; seq: number; status: string; final_message_id: string | null; usage: TokenUsage | null }
  | { type: 'turn_error'; conversation_id: string; turn_id: string; seq: number; error: IpcError }
  | { type: 'dream_progress'; model_id: string; steps: import('../state/useStepsStore').StepItem[]; chars_received: number; running: boolean }
  | { type: 'dream_report_ready'; proposal_count: number };

export interface WorkspaceFsEntry {
  name: string;
  rel_path: string;
  is_dir: boolean;
  size: number | null;
}

export interface WorkspaceFilePreview {
  rel_path: string;
  content: string;
  size: number;
  truncated: boolean;
}
