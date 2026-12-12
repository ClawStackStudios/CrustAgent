import { create } from 'zustand';
import { formatIpcError, ipc } from '../lib/ipc';
import type {
  ArtifactRecord,
  BrainSnapshot,
  BrainTier,
  WorkspaceArtifactSummary,
} from '../lib/types';

export type RightPanelTab = 'artifacts' | 'brain';

interface BrainPanelState {
  activeTab: RightPanelTab;
  artifacts: ArtifactRecord[];
  workspaceArtifacts: WorkspaceArtifactSummary[];
  selectedArtifactId: string | null;
  artifactContent: string;
  sessionStoryMd: string | null;
  brain: BrainSnapshot | null;
  busyEntryId: string | null;
  error: string | null;

  setActiveTab: (tab: RightPanelTab) => void;
  loadArtifacts: (conversationId: string, autoSelectLatest?: boolean) => Promise<void>;
  loadWorkspaceArtifacts: (workspaceId: string) => Promise<void>;
  selectArtifact: (conversationId: string, artifactId: string) => Promise<void>;
  loadBrain: (workspaceId: string) => Promise<void>;
  loadSessionStory: (conversationId: string) => Promise<void>;
  promoteEntry: (
    workspaceId: string,
    sourceEntryId: string | null,
    summary: string,
    content: string,
  ) => Promise<void>;
  forgetEntry: (tier: BrainTier, workspaceId: string, entryId: string) => Promise<void>;
}

export const useBrainPanelStore = create<BrainPanelState>((set, get) => ({
  activeTab: 'artifacts',
  artifacts: [],
  workspaceArtifacts: [],
  selectedArtifactId: null,
  artifactContent: '',
  sessionStoryMd: null,
  brain: null,
  busyEntryId: null,
  error: null,

  setActiveTab: (tab) => set({ activeTab: tab }),

  loadArtifacts: async (conversationId, autoSelectLatest = false) => {
    try {
      const artifacts = await ipc.listArtifacts(conversationId);
      const current = get().selectedArtifactId;
      const targetId = autoSelectLatest
        ? artifacts[0]?.id ?? null
        : artifacts.find((a) => a.id === current)?.id ?? artifacts[0]?.id ?? null;
      set({ artifacts, selectedArtifactId: targetId, error: null });
      if (targetId) {
        await get().selectArtifact(conversationId, targetId);
      } else {
        set({ artifactContent: '' });
      }
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  loadWorkspaceArtifacts: async (workspaceId) => {
    try {
      const workspaceArtifacts = await ipc.listWorkspaceArtifacts(workspaceId, 50);
      set({ workspaceArtifacts, error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  selectArtifact: async (conversationId, artifactId) => {
    try {
      const payload = await ipc.readArtifact(conversationId, artifactId);
      set({
        selectedArtifactId: payload.record.id,
        artifactContent: payload.content,
        error: null,
      });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  loadBrain: async (workspaceId) => {
    try {
      const brain = await ipc.getBrainState(workspaceId);
      set({ brain, error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  loadSessionStory: async (conversationId) => {
    try {
      const sessionStoryMd = await ipc.getSessionStory(conversationId);
      set({ sessionStoryMd, error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  promoteEntry: async (workspaceId, sourceEntryId, summary, content) => {
    set({ busyEntryId: sourceEntryId ?? 'new', error: null });
    try {
      const brain = await ipc.promoteBrainEntry(workspaceId, sourceEntryId, summary, content);
      set({ brain, busyEntryId: null });
    } catch (e) {
      set({ busyEntryId: null, error: formatIpcError(e) });
    }
  },

  forgetEntry: async (tier, workspaceId, entryId) => {
    set({ busyEntryId: entryId, error: null });
    try {
      const brain = await ipc.forgetBrainEntry(tier, workspaceId, entryId);
      set({ brain, busyEntryId: null });
    } catch (e) {
      set({ busyEntryId: null, error: formatIpcError(e) });
    }
  },
}));
