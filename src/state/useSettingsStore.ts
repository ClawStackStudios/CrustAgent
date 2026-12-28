import { create } from 'zustand';
import { formatIpcError, ipc } from '../lib/ipc';
import { useChatStreamStore } from './useChatStreamStore';
import type {
  ApiKeyStatus,
  AppSettings,
  ModelInfo,
  NudgeCadenceType,
  NudgesPayload,
  VaultUnlockMode,
  WebPermissionRuleRecord,
  WebRuleAction,
} from '../lib/types';

export type SettingsTab =
  | 'general'
  | 'identity'
  | 'openrouter'
  | 'permissions'
  | 'external'
  | 'nudges'
  | 'customizations'
  | 'background'
  | 'about'
  | 'project';

interface SettingsState {
  modalOpen: boolean;
  activeTab: SettingsTab;
  selectedProjectId: string | null;
  apiKeyStatus: ApiKeyStatus | null;
  models: ModelInfo[];
  syncingModels: boolean;
  decisionModels: ModelInfo[];
  syncingDecisionModels: boolean;
  settings: AppSettings;
  nudges: NudgesPayload;
  webRules: WebPermissionRuleRecord[];
  error: string | null;

  openModal: (tab?: SettingsTab) => void;
  openProjectSettings: (workspaceId: string) => void;
  closeModal: () => void;
  setActiveTab: (tab: SettingsTab) => void;
  hydrate: (workspaceId?: string | null) => Promise<void>;
  saveApiKey: (rawKey: string) => Promise<boolean>;
  saveApiKeyVault: (
    rawKey: string,
    mode: VaultUnlockMode,
    passphrase?: string | null,
  ) => Promise<boolean>;
  unlockVault: (passphrase: string) => Promise<boolean>;
  lockVault: () => Promise<void>;
  removeApiKey: () => Promise<void>;
  syncModels: (force?: boolean) => Promise<void>;
  syncDecisionModels: (force?: boolean) => Promise<void>;
  selectModel: (modelId: string, activeConversationId: string | null) => Promise<void>;
  updateSettings: (patch: Partial<AppSettings>) => Promise<void>;
  loadNudges: (workspaceId?: string | null) => Promise<void>;
  saveCustomNudge: (input: {
    id?: string | null;
    workspace_id?: string | null;
    name: string;
    prompt: string;
    cadence_type: NudgeCadenceType;
    cadence_value: number;
    enabled: boolean;
  }) => Promise<void>;
  deleteCustomNudge: (id: string, workspaceId?: string | null) => Promise<void>;
  loadWebRules: () => Promise<void>;
  addWebRule: (action: WebRuleAction, pattern: string) => Promise<boolean>;
  deleteWebRule: (id: string) => Promise<void>;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  modalOpen: false,
  activeTab: 'general',
  selectedProjectId: null,
  apiKeyStatus: null,
  models: [],
  syncingModels: false,
  decisionModels: [],
  syncingDecisionModels: false,
  settings: {
    default_model_id: null,
    global_permission_mode: 'secure',
    compaction_threshold_pct: 78,
    favorite_model_ids: [],
    decision_model_enabled: false,
    decision_model_id: null,
    reasoning_effort: 'default',
  },
  nudges: { builtin: [], custom: [] },
  webRules: [],
  error: null,

  openModal: (tab) =>
    set((s) => ({ modalOpen: true, activeTab: tab ?? s.activeTab, error: null })),
  openProjectSettings: (workspaceId) =>
    set({ modalOpen: true, activeTab: 'project', selectedProjectId: workspaceId, error: null }),
  closeModal: () => set({ modalOpen: false, error: null }),
  setActiveTab: (tab) => set({ activeTab: tab, error: null }),

  hydrate: async (workspaceId) => {
    try {
      const [keyStatus, settings, nudges, webRules] = await Promise.all([
        ipc.getApiKeyStatus(),
        ipc.getSettings(),
        ipc.listNudges(workspaceId),
        ipc.listWebRules(null),
      ]);
      set({ apiKeyStatus: keyStatus, settings, nudges, webRules, error: null });
      const [cached, cachedDecision] = await Promise.all([
        ipc.listModels(false).catch(() => []),
        ipc.listDecisionModels(false).catch(() => []),
      ]);
      if (cached.length > 0) set({ models: cached });
      if (cachedDecision.length > 0) set({ decisionModels: cachedDecision });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  saveApiKey: async (rawKey) => {
    try {
      const status = await ipc.setApiKey(rawKey);
      set({ apiKeyStatus: status, error: null });
      return true;
    } catch (e) {
      set({ error: formatIpcError(e) });
      return false;
    }
  },

  saveApiKeyVault: async (rawKey, mode, passphrase) => {
    try {
      const status = await ipc.setApiKeyVault(rawKey, mode, passphrase);
      set({ apiKeyStatus: status, error: null });
      return true;
    } catch (e) {
      set({ error: formatIpcError(e) });
      return false;
    }
  },

  unlockVault: async (passphrase) => {
    try {
      const status = await ipc.unlockVault(passphrase);
      set({ apiKeyStatus: status, error: null });
      if (get().models.length === 0) {
        const cached = await ipc.listModels(false).catch(() => []);
        if (cached.length > 0) set({ models: cached });
      }
      return true;
    } catch (e) {
      set({ error: formatIpcError(e) });
      return false;
    }
  },

  lockVault: async () => {
    try {
      const status = await ipc.lockVault();
      set({ apiKeyStatus: status, error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  removeApiKey: async () => {
    try {
      const status = await ipc.deleteApiKey();
      set({ apiKeyStatus: status, error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  syncModels: async (force = true) => {
    set({ syncingModels: true, error: null });
    try {
      const models = await ipc.listModels(force);
      set({ models, syncingModels: false });
      const current = get().settings.default_model_id;
      if (!current && models.length > 0) {
        const preferred =
          models.find((m) => m.id.includes('claude-sonnet') && m.supports_tools) ??
          models.find((m) => m.supports_tools) ??
          models[0];
        if (preferred) {
          await get().updateSettings({ default_model_id: preferred.id });
        }
      }
    } catch (e) {
      set({ syncingModels: false, error: formatIpcError(e) });
    }
  },

  syncDecisionModels: async (force = true) => {
    set({ syncingDecisionModels: true, error: null });
    try {
      const decisionModels = await ipc.listDecisionModels(force);
      set({ decisionModels, syncingDecisionModels: false });
      const current = get().settings.decision_model_id;
      if (!current && decisionModels.length > 0) {
        const preferred =
          decisionModels.find((m) => m.id.includes('jev')) ?? decisionModels[0];
        if (preferred) {
          await get().updateSettings({ decision_model_id: preferred.id });
        }
      }
    } catch (e) {
      set({ syncingDecisionModels: false, error: formatIpcError(e) });
    }
  },

  updateSettings: async (patch) => {
    try {
      const settings = await ipc.updateSettings(patch);
      set({ settings, error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  selectModel: async (modelId, activeConversationId) => {
    try {
      const settings = await ipc.updateSettings({ default_model_id: modelId });
      set({ settings, error: null });
      if (activeConversationId) {
        const conv = await ipc.updateConversationModel(activeConversationId, modelId);
        useChatStreamStore.getState().updateConversationRecord(conv);
      }
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  loadNudges: async (workspaceId) => {
    try {
      const nudges = await ipc.listNudges(workspaceId);
      set({ nudges });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  saveCustomNudge: async (input) => {
    try {
      await ipc.upsertCustomNudge(input);
      await get().loadNudges(input.workspace_id);
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  deleteCustomNudge: async (id, workspaceId) => {
    try {
      await ipc.deleteCustomNudge(id);
      await get().loadNudges(workspaceId);
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  loadWebRules: async () => {
    try {
      const webRules = await ipc.listWebRules(null);
      set({ webRules });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  addWebRule: async (action, pattern) => {
    try {
      await ipc.addWebRule(action, pattern, null);
      const webRules = await ipc.listWebRules(null);
      set({ webRules, error: null });
      return true;
    } catch (e) {
      set({ error: formatIpcError(e) });
      return false;
    }
  },

  deleteWebRule: async (id) => {
    try {
      await ipc.deleteWebRule(id);
      const webRules = await ipc.listWebRules(null);
      set({ webRules, error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },
}));
