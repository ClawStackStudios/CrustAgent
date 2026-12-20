import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';

export type AutomationCadence = 'hourly' | 'daily' | 'weekday' | 'weekly' | 'custom';
export type AutomationConvMode = 'same' | 'new';

export interface AutomationRecord {
  id: string;
  workspace_id: string;
  name: string;
  prompt: string;
  model_id: string | null;
  conversation_mode: AutomationConvMode;
  target_conversation_id: string | null;
  cadence: AutomationCadence;
  time_hhmm: string;
  cron_expr: string | null;
  enabled: boolean;
  last_run_at: string | null;
  next_run_at: string | null;
  created_at: string;
  updated_at: string;
}

export interface AutomationRunRecord {
  id: string;
  automation_id: string;
  conversation_id: string | null;
  status: string;
  summary: string | null;
  started_at: string;
  finished_at: string | null;
}

export interface CreateAutomationInput {
  workspace_id: string;
  name: string;
  prompt: string;
  model_id?: string | null;
  conversation_mode: AutomationConvMode;
  target_conversation_id?: string | null;
  cadence: AutomationCadence;
  time_hhmm: string;
  cron_expr?: string | null;
  enabled?: boolean;
}

export const EMPTY_RUNS: AutomationRunRecord[] = [];

interface AutomationsState {
  viewOpen: boolean;
  automations: AutomationRecord[];
  runsByAutoId: Record<string, AutomationRunRecord[]>;
  loading: boolean;
  setViewOpen: (open: boolean) => void;
  loadAutomations: (workspaceId?: string | null) => Promise<void>;
  createAutomation: (input: CreateAutomationInput) => Promise<AutomationRecord>;
  toggleAutomation: (id: string, enabled: boolean) => Promise<void>;
  deleteAutomation: (id: string) => Promise<void>;
  runNow: (id: string) => Promise<AutomationRunRecord>;
  loadRuns: (id: string) => Promise<void>;
}

export const useAutomationsStore = create<AutomationsState>((set, get) => ({
  viewOpen: false,
  automations: [],
  runsByAutoId: {},
  loading: false,
  setViewOpen: (open) => set({ viewOpen: open }),
  loadAutomations: async (workspaceId) => {
    set({ loading: true });
    try {
      const rows = await invoke<AutomationRecord[]>('list_automations', {
        workspaceId: workspaceId ?? null,
      });
      set({ automations: rows });
    } finally {
      set({ loading: false });
    }
  },
  createAutomation: async (input) => {
    const created = await invoke<AutomationRecord>('create_automation', { input });
    set((s) => ({ automations: [created, ...s.automations] }));
    return created;
  },
  toggleAutomation: async (id, enabled) => {
    const updated = await invoke<AutomationRecord>('toggle_automation', {
      automationId: id,
      enabled,
    });
    set((s) => ({
      automations: s.automations.map((a) => (a.id === id ? updated : a)),
    }));
  },
  deleteAutomation: async (id) => {
    await invoke<boolean>('delete_automation', { automationId: id });
    set((s) => ({
      automations: s.automations.filter((a) => a.id !== id),
    }));
  },
  runNow: async (id) => {
    const run = await invoke<AutomationRunRecord>('run_automation_now', { automationId: id });
    await get().loadRuns(id);
    return run;
  },
  loadRuns: async (id) => {
    const rows = await invoke<AutomationRunRecord[]>('list_automation_runs', {
      automationId: id,
      limit: 20,
    });
    set((s) => ({ runsByAutoId: { ...s.runsByAutoId, [id]: rows } }));
  },
}));
