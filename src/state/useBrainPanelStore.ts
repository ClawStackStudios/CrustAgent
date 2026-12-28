import { create } from 'zustand';
import { formatIpcError, ipc } from '../lib/ipc';
import type {
  ArtifactRecord,
  BrainSnapshot,
  BrainTier,
  GitDiffFile,
  WorkspaceArtifactSummary,
} from '../lib/types';

export type RightPanelMode = 'artifact' | 'overview' | 'review' | 'files' | 'terminal' | 'brain';
export type RightPanelTab = 'artifacts' | 'brain';
export type PanelSide = 'right' | 'left';
export type DiffSource = 'uncommitted' | 'agent_edits';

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
  closedArtifactTabsByConv: Record<string, string[]>;
  artifactContentByConv: Record<string, string>;
  agentEditsByConv: Record<string, GitDiffFile[]>;
  artifacts: ArtifactRecord[];
  workspaceArtifacts: WorkspaceArtifactSummary[];
  selectedArtifactId: string | null;
  artifactContent: string;
  sessionStoryMd: string | null;
  brain: BrainSnapshot | null;
  busyEntryId: string | null;
  error: string | null;
  focusedDiffPath: string | null;
  diffSource: DiffSource;
  sectionOpen: Record<string, boolean>;

  setMode: (mode: RightPanelMode) => void;
  setActiveTab: (tab: RightPanelTab) => void;
  setPanelSide: (side: PanelSide) => void;
  togglePanelSide: () => void;
  setPanelExpanded: (expanded: boolean) => void;
  togglePanelExpanded: () => void;
  setDiffSource: (source: DiffSource) => void;
  openDiffFile: (path: string, source?: DiffSource) => void;
  clearFocusedDiffPath: () => void;
  toggleSection: (id: string, defaultOpen?: boolean) => void;
  loadAgentEdits: (conversationId: string) => Promise<void>;
  setCurrentConversation: (conversationId: string | null) => void;
  loadArtifacts: (conversationId: string, autoSelectLatest?: boolean) => Promise<void>;
  loadWorkspaceArtifacts: (workspaceId: string) => Promise<void>;
  selectArtifact: (conversationId: string, artifactId: string) => Promise<void>;
  closeArtifactTab: (conversationId: string, artifactId: string) => void;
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
  closedArtifactTabsByConv: {},
  artifactContentByConv: {},
  agentEditsByConv: {},
  artifacts: [],
  workspaceArtifacts: [],
  selectedArtifactId: null,
  artifactContent: '',
  sessionStoryMd: null,
  brain: null,
  busyEntryId: null,
  error: null,
  focusedDiffPath: null,
  diffSource: 'uncommitted',
  sectionOpen: {},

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
  setDiffSource: (diffSource) => set({ diffSource }),
  openDiffFile: (path, source) =>
    set((s) => ({
      focusedDiffPath: path,
      diffSource: source ?? s.diffSource,
      mode: 'review',
      activeTab: 'artifacts',
    })),
  clearFocusedDiffPath: () => set({ focusedDiffPath: null }),
  toggleSection: (id, defaultOpen = true) =>
    set((s) => ({
      sectionOpen: { ...s.sectionOpen, [id]: !(s.sectionOpen[id] ?? defaultOpen) },
    })),
  loadAgentEdits: async (conversationId) => {
    try {
      const files = await ipc.listAgentEdits(conversationId);
      set((s) => ({
        agentEditsByConv: { ...s.agentEditsByConv, [conversationId]: files },
      }));
    } catch {
      /* non-fatal */
    }
  },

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
      const closed = state.closedArtifactTabsByConv[conversationId] ?? [];
      const openArtifacts = artifacts.filter((a) => !closed.includes(a.id));
      const current = state.activeArtifactByConv[conversationId] ?? null;
      const targetId = autoSelectLatest
        ? artifacts[0]?.id ?? null
        : openArtifacts.find((a) => a.id === current)?.id ?? openArtifacts[0]?.id ?? null;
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
        const prevClosed = s.closedArtifactTabsByConv[conversationId] ?? [];
        const nextClosed = prevClosed.filter((id) => id !== payload.record.id);
        return {
          closedArtifactTabsByConv:
            nextClosed.length === prevClosed.length
              ? s.closedArtifactTabsByConv
              : { ...s.closedArtifactTabsByConv, [conversationId]: nextClosed },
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

  closeArtifactTab: (conversationId, artifactId) => {
    const state = get();
    const prevClosed = state.closedArtifactTabsByConv[conversationId] ?? [];
    const nextClosed = prevClosed.includes(artifactId) ? prevClosed : [...prevClosed, artifactId];
    const allArtifacts = state.artifactsByConv[conversationId] ?? state.artifacts;
    const prevOpen = allArtifacts.filter((a) => !prevClosed.includes(a.id));
    const remainingOpen = allArtifacts.filter((a) => !nextClosed.includes(a.id));
    const activeId = state.activeArtifactByConv[conversationId] ?? state.selectedArtifactId;
    const isCurrent = state.currentConversationId === null || state.currentConversationId === conversationId;

    if (remainingOpen.length === 0) {
      set((s) => ({
        closedArtifactTabsByConv: { ...s.closedArtifactTabsByConv, [conversationId]: nextClosed },
        activeArtifactByConv: { ...s.activeArtifactByConv, [conversationId]: null },
        artifactContentByConv: { ...s.artifactContentByConv, [conversationId]: '' },
        ...(isCurrent
          ? {
              selectedArtifactId: null,
              artifactContent: '',
              mode: 'overview',
              activeTab: 'artifacts',
            }
          : {}),
      }));
      return;
    }

    if (activeId === artifactId) {
      const closedIdx = prevOpen.findIndex((a) => a.id === artifactId);
      const nextArtifact =
        (closedIdx >= 0 ? prevOpen[closedIdx + 1] ?? prevOpen[closedIdx - 1] : undefined) ??
        remainingOpen[0];
      set((s) => ({
        closedArtifactTabsByConv: { ...s.closedArtifactTabsByConv, [conversationId]: nextClosed },
      }));
      void get().selectArtifact(conversationId, nextArtifact.id);
      return;
    }

    set((s) => ({
      closedArtifactTabsByConv: { ...s.closedArtifactTabsByConv, [conversationId]: nextClosed },
    }));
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
