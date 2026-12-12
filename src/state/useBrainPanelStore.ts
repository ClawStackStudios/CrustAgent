import { create } from 'zustand';
import { formatIpcError, ipc } from '../lib/ipc';
import type { ArtifactRecord, BrainSnapshot, BrainTier, WorkspaceArtifactSummary } from '../lib/types';

export type RightPanelMode = 'artifact' | 'overview' | 'review' | 'terminal' | 'brain';
export type RightPanelTab = 'artifacts' | 'brain';
export type PanelSide = 'right' | 'left';

const PANEL_SIDE_KEY = 'crustagent.panelSide';

function readPanelSide(): PanelSide {
  try {
    return typeof window !== 'undefined' && window.localStorage.getItem(PANEL_SIDE_KEY) === 'left' ? 'left' : 'right';
  } catch { return 'right'; }
}

function writePanelSide(side: PanelSide): void {
  try { if (typeof window !== 'undefined') window.localStorage.setItem(PANEL_SIDE_KEY, side); } catch { /* noop */ }
}

interface BrainPanelState {
  mode: RightPanelMode;
  activeTab: RightPanelTab;
  panelSide: PanelSide;
  panelExpanded: boolean;
  currentConversationId: string | null;
  artifactsByConv: Record<string, ArtifactRecord[]>;
  activeArtifactByConv: Record<string, string | null>;
  artifactContentByConv: Record<string, string>;
  artifacts: ArtifactRecord[];
  workspaceArtifacts: WorkspaceArtifactSummary[];
  selectedArtifactId: string | null;
  artifactContent: string;
  sessionStoryMd: string | null;
  brain: BrainSnapshot | null;
  busyEntryId: string | null;
  error: string | null;

  setMode: (mode: RightPanelMode) => void;
  setActiveTab: (tab: RightPanelTab) => void;
  setPanelSide: (side: PanelSide) => void;
  togglePanelSide: () => void;
  setPanelExpanded: (expanded: boolean) => void;
  togglePanelExpanded: () => void;
  setCurrentConversation: (conversationId: string | null) => void;
  loadArtifacts: (conversationId: string, autoSelectLatest?: boolean) => Promise<void>;
  loadWorkspaceArtifacts: (workspaceId: string) => Promise<void>;
  selectArtifact: (conversationId: string, artifactId: string) => Promise<void>;
  loadBrain: (workspaceId: string) => Promise<void>;
  loadSessionStory: (conversationId: string) => Promise<void>;
  promoteEntry: (workspaceId: string, sourceEntryId: string | null, summary: string, content: string) => Promise<void>;
  forgetEntry: (tier: BrainTier, workspaceId: string, entryId: string) => Promise<void>;
}

export const useBrainPanelStore = create<BrainPanelState>((set, get) => ({
  mode: 'artifact',
  activeTab: 'artifacts',
  panelSide: readPanelSide(),
  panelExpanded: false,
  currentConversationId: null,
  artifactsByConv: {},
  activeArtifactByConv: {},
  artifactContentByConv: {},
  artifacts: [],
  workspaceArtifacts: [],
  selectedArtifactId: null,
  artifactContent: '',
  sessionStoryMd: null,
  brain: null,
  busyEntryId: null,
  error: null,

  setMode: (mode) => set({ mode, activeTab: mode === 'brain' ? 'brain' : 'artifacts' }),
  setActiveTab: (tab) => set({ activeTab: tab, mode: tab === 'brain' ? 'brain' : 'artifact' }),
  setPanelSide: (side) => {
    writePanelSide(side);
    set({ panelSide: side });
  },
  togglePanelSide: () => {
    const next: PanelSide = get().panelSide === 'right' ? 'left' : 'right';
    writePanelSide(next);
    set({ panelSide: next });
  },
  setPanelExpanded: (expanded) => set({ panelExpanded: expanded }),
  togglePanelExpanded: () => set((s) => ({ panelExpanded: !s.panelExpanded })),

  setCurrentConversation: (conversationId) =>
    set((s) =>
      conversationId
        ? {
            currentConversationId: conversationId,
            artifacts: s.artifactsByConv[conversationId] ?? [],
            selectedArtifactId: s.activeArtifactByConv[conversationId] ?? null,
            artifactContent: s.artifactContentByConv[conversationId] ?? '',
          }
        : { currentConversationId: null, artifacts: [], selectedArtifactId: null, artifactContent: '' },
    ),

  loadArtifacts: async (conversationId, autoSelectLatest = false) => {
    try {
      const artifacts = await ipc.listArtifacts(conversationId);
      const state = get();
      const current = state.activeArtifactByConv[conversationId] ?? null;
      const targetId = autoSelectLatest
        ? artifacts[0]?.id ?? null
        : artifacts.find((a) => a.id === current)?.id ?? artifacts[0]?.id ?? null;
      const isCurrent = state.currentConversationId === null || state.currentConversationId === conversationId;

      set((s) => ({
        currentConversationId: isCurrent ? conversationId : s.currentConversationId,
        artifactsByConv: { ...s.artifactsByConv, [conversationId]: artifacts },
        activeArtifactByConv: { ...s.activeArtifactByConv, [conversationId]: targetId },
        ...(isCurrent ? { artifacts, selectedArtifactId: targetId } : {}),
        error: null,
      }));

      if (targetId) {
        await get().selectArtifact(conversationId, targetId);
      } else {
        set((s) => ({
          artifactContentByConv: { ...s.artifactContentByConv, [conversationId]: '' },
          ...(s.currentConversationId === conversationId ? { artifactContent: '' } : {}),
        }));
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
      set((s) => {
        const isCurrent = s.currentConversationId === null || s.currentConversationId === conversationId;
        return {
          ...(isCurrent
            ? {
                activeArtifactByConv: { ...s.activeArtifactByConv, [conversationId]: payload.record.id },
                artifactContentByConv: { ...s.artifactContentByConv, [conversationId]: payload.content },
              }
            : {}),
          selectedArtifactId: payload.record.id,
          artifactContent: payload.content,
          error: null,
        };
      });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  loadBrain: async (workspaceId) => {
    try {
      set({ brain: await ipc.getBrainState(workspaceId), error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  loadSessionStory: async (conversationId) => {
    try {
      set({ sessionStoryMd: await ipc.getSessionStory(conversationId), error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  promoteEntry: async (workspaceId, sourceEntryId, summary, content) => {
    set({ busyEntryId: sourceEntryId ?? 'new', error: null });
    try {
      set({ brain: await ipc.promoteBrainEntry(workspaceId, sourceEntryId, summary, content), busyEntryId: null });
    } catch (e) {
      set({ busyEntryId: null, error: formatIpcError(e) });
    }
  },

  forgetEntry: async (tier, workspaceId, entryId) => {
    set({ busyEntryId: entryId, error: null });
    try {
      set({ brain: await ipc.forgetBrainEntry(tier, workspaceId, entryId), busyEntryId: null });
    } catch (e) {
      set({ busyEntryId: null, error: formatIpcError(e) });
    }
  },
}));
