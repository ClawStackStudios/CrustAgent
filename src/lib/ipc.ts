import { Channel, invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import type {
  AllowedDirRecord,
  ApiKeyStatus,
  AppInfo,
  AppSettings,
  ArtifactContentPayload,
  ArtifactRecord,
  BrainSnapshot,
  BrainTier,
  ClassifierConditionRecord,
  CompactionCheckpointRecord,
  ConversationDetail,
  ConversationRecord,
  ConversationSummary,
  CustomizationsOverview,
  CustomNudgeRecord,
  GateDecision,
  HarnessEvent,
  ModelInfo,
  NudgeCadenceType,
  NudgesPayload,
  PermissionMode,
  ReasoningEffort,
  SkillSummary,
  SlashCommandItem,
  VaultUnlockMode,
  WebPermissionRuleRecord,
  WebRuleAction,
  WorkspaceArtifactSummary,
  WorkspaceConversationsGroup,
  WorkspaceFilePreview,
  WorkspaceFsEntry,
  WorkspaceGitDiff,
  WorkspaceSettingsPayload,
  WorkspaceSummary,
} from './types';

export function subscribeEvents(onEvent: (ev: HarnessEvent) => void): Promise<void> {
  const channel = new Channel<HarnessEvent>();
  channel.onmessage = onEvent;
  return invoke<void>('subscribe_events', { onEvent: channel });
}

export const ipc = {
  ping: () => invoke<AppInfo>('ping'),

  // Folder dialog (strictly dialog:allow-open)
  pickDirectory: async (title: string): Promise<string | null> => {
    const selected = await open({ directory: true, multiple: false, title });
    return typeof selected === 'string' ? selected : null;
  },

  // Settings & OWASP Keyring / Encrypted Fallback Vault
  getApiKeyStatus: () => invoke<ApiKeyStatus>('get_api_key_status'),
  setApiKey: (key: string) => invoke<ApiKeyStatus>('set_api_key', { key }),
  setApiKeyVault: (key: string, mode: VaultUnlockMode, passphrase?: string | null) =>
    invoke<ApiKeyStatus>('set_api_key_vault', {
      key,
      mode,
      passphrase: passphrase ?? null,
    }),
  unlockVault: (passphrase: string) => invoke<ApiKeyStatus>('unlock_vault', { passphrase }),
  lockVault: () => invoke<ApiKeyStatus>('lock_vault'),
  deleteApiKey: () => invoke<ApiKeyStatus>('delete_api_key'),
  listModels: (forceRefresh = false) =>
    invoke<ModelInfo[]>('list_models', { forceRefresh }),
  listDecisionModels: (forceRefresh = false) =>
    invoke<ModelInfo[]>('list_decision_models', { forceRefresh }),
  testChatModel: (modelId: string) =>
    invoke<import('./types').ModelTestResult>('test_chat_model', { modelId }),
  testDecisionModel: (modelId: string) =>
    invoke<import('./types').ModelTestResult>('test_decision_model', { modelId }),
  getSettings: () => invoke<AppSettings>('get_settings'),
  updateSettings: (patch: Partial<AppSettings>) =>
    invoke<AppSettings>('update_settings', { patch }),
  listNudges: (workspaceId?: string | null) =>
    invoke<NudgesPayload>('list_nudges', { workspaceId: workspaceId ?? null }),
  upsertCustomNudge: (input: {
    id?: string | null;
    workspace_id?: string | null;
    name: string;
    prompt: string;
    cadence_type: NudgeCadenceType;
    cadence_value: number;
    enabled: boolean;
  }) => invoke<CustomNudgeRecord>('upsert_custom_nudge', { input }),
  deleteCustomNudge: (id: string) => invoke<void>('delete_custom_nudge', { id }),
  listWebRules: (workspaceId?: string | null) =>
    invoke<WebPermissionRuleRecord[]>('list_web_rules', { workspaceId: workspaceId ?? null }),
  addWebRule: (action: WebRuleAction, pattern: string, workspaceId?: string | null) =>
    invoke<WebPermissionRuleRecord>('add_web_rule', {
      workspaceId: workspaceId ?? null,
      action,
      pattern,
    }),
  deleteWebRule: (id: string) => invoke<void>('delete_web_rule', { id }),

  // Workspaces & Conversations
  listWorkspaces: () => invoke<WorkspaceSummary[]>('list_workspaces'),
  openGlobalSession: (modelId?: string | null) =>
    invoke<[WorkspaceSummary, ConversationSummary]>('open_global_session', {
      modelId: modelId ?? null,
    }),
  addWorkspace: (rootPath: string) =>
    invoke<WorkspaceSummary>('add_workspace', { rootPath }),
  removeWorkspace: (workspaceId: string) =>
    invoke<void>('remove_workspace', { workspaceId }),
  getWorkspaceSettings: (workspaceId: string) =>
    invoke<WorkspaceSettingsPayload>('get_workspace_settings', { workspaceId }),
  updateWorkspacePermissionMode: (workspaceId: string, mode: PermissionMode | null) =>
    invoke<WorkspaceSummary>('update_workspace_permission_mode', { workspaceId, mode }),
  addAllowedExternalDir: (workspaceId: string, path: string) =>
    invoke<AllowedDirRecord>('add_allowed_external_dir', { workspaceId, path }),
  removeAllowedExternalDir: (dirId: string) =>
    invoke<void>('remove_allowed_external_dir', { dirId }),
  deletePermissionRule: (ruleId: string) =>
    invoke<void>('delete_permission_rule', { ruleId }),

  listConversations: (workspaceId: string, query?: string) =>
    invoke<ConversationSummary[]>('list_conversations', {
      workspaceId,
      query: query ?? null,
    }),
  createConversation: (workspaceId: string, modelId?: string | null) =>
    invoke<ConversationSummary>('create_conversation', {
      workspaceId,
      modelId: modelId ?? null,
    }),
  renameConversation: (conversationId: string, title: string) =>
    invoke<ConversationRecord>('rename_conversation', { conversationId, title }),
  forkConversation: (conversationId: string, upToMessageId: string) =>
    invoke<ConversationSummary>('fork_conversation', { conversationId, upToMessageId }),
  archiveConversation: (conversationId: string) =>
    invoke<string>('archive_conversation', { conversationId }),
  listArchivedWorkspaceConversations: (query?: string) =>
    invoke<WorkspaceConversationsGroup[]>('list_archived_workspace_conversations', {
      query: query ?? null,
    }),
  recallArchivedConversation: (conversationId: string) =>
    invoke<ConversationSummary>('recall_archived_conversation', { conversationId }),
  deleteConversation: (conversationId: string) =>
    invoke<void>('delete_conversation', { conversationId }),
  getConversationDetail: (conversationId: string) =>
    invoke<ConversationDetail>('get_conversation_detail', { conversationId }),
  listWorkspaceDir: (workspaceId: string, relPath?: string | null) =>
    invoke<WorkspaceFsEntry[]>('list_workspace_dir', {
      workspaceId,
      relPath: relPath ?? null,
    }),
  readWorkspaceFile: (workspaceId: string, relPath: string) =>
    invoke<WorkspaceFilePreview>('read_workspace_file', {
      workspaceId,
      relPath,
    }),

  // Chat Loop & Gates
  sendMessage: (conversationId: string, content: string, modelId?: string | null) =>
    invoke<{ conversation_id: string; started: boolean }>('send_message', {
      conversationId,
      content,
      modelId: modelId ?? null,
    }),
  cancelTurn: (conversationId: string) =>
    invoke<boolean>('cancel_turn', { conversationId }),
  resolveGate: (gateId: string, decision: GateDecision) =>
    invoke<string | null>('resolve_gate', { gateId, decision }),
  compactConversation: (conversationId: string) =>
    invoke<CompactionCheckpointRecord>('compact_conversation', { conversationId }),
  updateConversationModel: (conversationId: string, modelId: string) =>
    invoke<ConversationRecord>('update_conversation_model', { conversationId, modelId }),
  setConversationReasoningEffort: (conversationId: string, effort: ReasoningEffort) =>
    invoke<ConversationRecord>('set_conversation_reasoning_effort', { conversationId, effort }),
  releaseReconstructionMode: (conversationId: string) =>
    invoke<ConversationRecord>('release_reconstruction_mode', { conversationId }),
  cancelGoal: (conversationId: string) =>
    invoke<ConversationRecord>('cancel_goal', { conversationId }),
  resumeGoal: (conversationId: string, extraContinuations?: number) =>
    invoke<ConversationRecord>('resume_goal', {
      conversationId,
      extraContinuations: extraContinuations ?? null,
    }),
  exitPlanMode: (conversationId: string) =>
    invoke<ConversationRecord>('exit_plan_mode', { conversationId }),

  // Artifacts & Living Brain
  listArtifacts: (conversationId: string) =>
    invoke<ArtifactRecord[]>('list_artifacts', { conversationId }),
  listWorkspaceArtifacts: (workspaceId: string, limit?: number) =>
    invoke<WorkspaceArtifactSummary[]>('list_workspace_artifacts', {
      workspaceId,
      limit: limit ?? null,
    }),
  listWorkspaceSkills: (workspaceId: string) =>
    invoke<SkillSummary[]>('list_workspace_skills', { workspaceId }),
  getSessionStory: (conversationId: string) =>
    invoke<string | null>('get_session_story', { conversationId }),
  readArtifact: (conversationId: string, artifactId: string) =>
    invoke<ArtifactContentPayload>('read_artifact', { conversationId, artifactId }),
  getBrainState: (workspaceId: string) =>
    invoke<BrainSnapshot>('get_brain_state', { workspaceId }),
  promoteBrainEntry: (
    workspaceId: string,
    sourceEntryId: string | null,
    summary: string,
    content: string,
  ) =>
    invoke<BrainSnapshot>('promote_brain_entry', {
      workspaceId,
      sourceEntryId,
      summary,
      content,
    }),
  forgetBrainEntry: (tier: BrainTier, workspaceId: string, entryId: string) =>
    invoke<BrainSnapshot>('forget_brain_entry', { tier, workspaceId, entryId }),

  // Classifier, Hooks Trust, Customizations, Workbench & Terminal
  listClassifierConditions: (workspaceId?: string | null) =>
    invoke<ClassifierConditionRecord[]>('list_classifier_conditions', {
      workspaceId: workspaceId ?? null,
    }),
  addClassifierCondition: (params: {
    workspaceId: string | null;
    toolMatcher: string;
    conditionKind: string;
    pattern: string;
    action: string;
    description: string;
  }) =>
    invoke<ClassifierConditionRecord>('add_classifier_condition', {
      input: {
        workspace_id: params.workspaceId,
        tool_matcher: params.toolMatcher,
        condition_kind: params.conditionKind,
        pattern: params.pattern,
        action: params.action,
        description: params.description,
      },
    }),
  deleteClassifierCondition: (id: string) =>
    invoke<void>('delete_classifier_condition', { id }),
  clearSessionWhitelist: (conversationId?: string | null) =>
    invoke<void>('clear_session_whitelist', { conversationId: conversationId ?? null }),
  setWorkspaceHooksTrusted: (workspaceId: string, trusted: boolean) =>
    invoke<void>('set_workspace_hooks_trusted', { workspaceId, trusted }),
  listAllWorkspaceConversations: (query?: string) =>
    invoke<WorkspaceConversationsGroup[]>('list_all_workspace_conversations', {
      query: query ?? null,
    }),
  getWorkspaceGitDiff: (workspaceId: string) =>
    invoke<WorkspaceGitDiff>('get_workspace_git_diff', { workspaceId }),
  listAgentEdits: (conversationId: string) =>
    invoke<import('./types').GitDiffFile[]>('list_agent_edits', { conversationId }),
  killTerminalCommand: (commandId: string) =>
    invoke<boolean>('kill_terminal_command', { commandId }),
  runUserTerminalCommand: (
    workspaceId: string,
    command: string,
    conversationId?: string | null,
    taskId?: string | null,
  ) =>
    invoke<{
      task_id: string;
      command_id: string;
      exit_code: number | null;
      output: string;
      timed_out: boolean;
      cancelled: boolean;
      truncated: boolean;
      duration_ms: number;
    }>('run_user_terminal_command', {
      workspaceId,
      conversationId: conversationId ?? null,
      taskId: taskId ?? null,
      command,
    }),
  listTerminalTasks: (
    workspaceId?: string | null,
    conversationId?: string | null,
    runningOnly?: boolean,
  ) =>
    invoke<import('../state/useTerminalTasksStore').TaskSnapshot[]>('list_terminal_tasks', {
      workspaceId: workspaceId ?? null,
      conversationId: conversationId ?? null,
      runningOnly: runningOnly ?? false,
    }),
  dismissTerminalTask: (taskId: string) =>
    invoke<boolean>('dismiss_terminal_task', { taskId }),
  ptySpawn: (
    workspaceId: string,
    cols: number,
    rows: number,
    conversationId?: string | null,
  ) =>
    invoke<import('../state/usePtyStore').PtySnapshot>('pty_spawn', {
      workspaceId,
      conversationId: conversationId ?? null,
      cols,
      rows,
    }),
  ptyWrite: (ptyId: string, data: string) =>
    invoke<void>('pty_write', { ptyId, data }),
  ptyResize: (ptyId: string, cols: number, rows: number) =>
    invoke<void>('pty_resize', { ptyId, cols, rows }),
  ptyClose: (ptyId: string) =>
    invoke<boolean>('pty_close', { ptyId }),
  ptyList: (workspaceId?: string | null) =>
    invoke<import('../state/usePtyStore').PtySnapshot[]>('pty_list', {
      workspaceId: workspaceId ?? null,
    }),
  listWorkspaceTerminalHistory: (workspaceId: string, limit?: number) =>
    invoke<
      Array<{
        conversation_id: string;
        conversation_title: string;
        tool_run_id: string;
        status: string;
        duration_ms: number | null;
        args_json: string;
        result_json: string | null;
        created_at: string;
      }>
    >('list_workspace_terminal_history', { workspaceId, limit: limit ?? 100 }),
  resolveQuestion: (
    questionId: string,
    resolution: import('../state/useQuestionsStore').QuestionResolution,
  ) => invoke<boolean>('resolve_question', { questionId, resolution }),
  listCustomizationsOverview: (workspaceId?: string | null) =>
    invoke<CustomizationsOverview>('list_customizations_overview', {
      workspaceId: workspaceId ?? null,
    }),
  togglePlugin: (workspaceId: string | null, pluginName: string, enabled: boolean) =>
    invoke<CustomizationsOverview>('toggle_plugin', {
      workspaceId: workspaceId ?? null,
      pluginName,
      enabled,
    }),
  togglePluginHooks: (workspaceId: string | null, pluginName: string, allowHooks: boolean) =>
    invoke<CustomizationsOverview>('toggle_plugin_hooks', {
      workspaceId: workspaceId ?? null,
      pluginName,
      allowHooks,
    }),
  toggleUserHook: (
    workspaceId: string | null,
    sourcePath: string,
    hookName: string,
    enabled: boolean,
  ) =>
    invoke<CustomizationsOverview>('toggle_user_hook', {
      workspaceId: workspaceId ?? null,
      sourcePath,
      hookName,
      enabled,
    }),
  listSlashCommands: (workspaceId?: string | null) =>
    invoke<SlashCommandItem[]>('list_slash_commands', {
      workspaceId: workspaceId ?? null,
    }),
  resolveOption4: (toolName: string, target: string, rawInput: string) =>
    invoke<
      | {
          kind: 'save_condition';
          tool_matcher: string;
          condition_kind: string;
          pattern: string;
          action: string;
          description: string;
          matches_current: boolean;
        }
      | { kind: 'deny_with_guidance'; guidance: string }
    >('resolve_option4', { toolName, target, rawInput }),
  runCorpusDream: (workspaceId?: string | null) =>
    invoke<import('./types').DreamReport>('run_corpus_dream', {
      workspaceId: workspaceId ?? null,
    }),
  getLatestDreamReport: () =>
    invoke<import('./types').DreamReport | null>('get_latest_dream_report'),
  applyDreamProposal: (proposalId: string) =>
    invoke<import('./types').DreamReport>('apply_dream_proposal', { proposalId }),
  dismissDreamProposal: (proposalId: string) =>
    invoke<import('./types').DreamReport>('dismiss_dream_proposal', { proposalId }),
  readGlobalCoreFiles: () =>
    invoke<GlobalCoreFileStatus[]>('read_global_core_files'),
  saveGlobalCoreFile: (filename: string, content: string) =>
    invoke<GlobalCoreFileStatus[]>('save_global_core_file', { filename, content }),
  deleteGlobalCoreFile: (filename: string) =>
    invoke<GlobalCoreFileStatus[]>('delete_global_core_file', { filename }),
};

export interface GlobalCoreFileStatus {
  filename: string;
  path: string;
  exists: boolean;
  content: string;
  char_count: number;
  max_chars: number;
  near_limit: boolean;
  truncated: boolean;
}

export function formatIpcError(err: unknown): string {
  if (typeof err === 'object' && err !== null && 'message' in err) {
    return String((err as { message: unknown }).message);
  }
  return String(err);
}
