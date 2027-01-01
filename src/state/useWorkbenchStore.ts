import { create } from 'zustand';
import { formatIpcError, ipc } from '../lib/ipc';
import type { ConversationSummary, PermissionMode, WorkspaceSummary } from '../lib/types';

interface WorkbenchState {
  workspaces: WorkspaceSummary[];
  activeWorkspaceId: string | null;
  conversations: ConversationSummary[];
  conversationsByWorkspace: Record<string, ConversationSummary[]>;
  collapsedWorkspaces: Record<string, boolean>;
  activeConversationId: string | null;
  searchQuery: string;
  leftSidebarOpen: boolean;
  rightPanelOpen: boolean;
  leftWidth: number;
  rightWidth: number;
  projectSettingsOpen: boolean;
  error: string | null;

  hydrateWorkspaces: () => Promise<void>;
  openGlobalSession: (modelId?: string | null) => Promise<string | null>;
  selectWorkspace: (workspaceId: string) => Promise<void>;
  addWorkspaceViaDialog: () => Promise<void>;
  removeWorkspace: (workspaceId: string) => Promise<void>;
  updateWorkspaceMode: (workspaceId: string, mode: PermissionMode | null) => Promise<void>;
  refreshConversations: (query?: string) => Promise<void>;
  refreshAllWorkspaceConversations: (query?: string) => Promise<void>;
  toggleWorkspaceCollapsed: (wsId: string) => void;
  setAllWorkspacesCollapsed: (collapsed: boolean) => void;
  selectProjectConversation: (wsId: string, convId: string) => void;
  createNewChat: (modelId?: string | null, workspaceId?: string) => Promise<string | null>;
  selectConversation: (conversationId: string | null) => void;
  renameConversation: (conversationId: string, title: string) => Promise<void>;
  forkConversation: (conversationId: string, upToMessageId: string) => Promise<string | null>;
  archiveConversation: (conversationId: string) => Promise<string | null>;
  recallArchivedConversation: (conversationId: string) => Promise<string>;
  deleteConversation: (conversationId: string) => Promise<void>;
  setSearchQuery: (q: string) => void;
  toggleLeftSidebar: () => void;
  setRightPanelOpen: (open: boolean) => void;
  setLeftWidth: (w: number) => void;
  setRightWidth: (w: number) => void;
  setProjectSettingsOpen: (open: boolean) => void;
}

export const useWorkbenchStore = create<WorkbenchState>((set, get) => ({
  workspaces: [],
  activeWorkspaceId: null,
  conversations: [],
  conversationsByWorkspace: {},
  collapsedWorkspaces: {},
  activeConversationId: null,
  searchQuery: '',
  leftSidebarOpen: true,
  rightPanelOpen: false,
  leftWidth: 260,
  rightWidth: 420,
  projectSettingsOpen: false,
  error: null,

  hydrateWorkspaces: async () => {
    try {
      const workspaces = await ipc.listWorkspaces();
      const prev = get().activeWorkspaceId;
      const activeWorkspaceId =
        workspaces.find((w) => w.id === prev)?.id ?? workspaces[0]?.id ?? null;
      set({ workspaces, activeWorkspaceId, error: null });
      await get().refreshAllWorkspaceConversations();
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  openGlobalSession: async (modelId) => {
    try {
      const [ws, conv] = await ipc.openGlobalSession(modelId);
      await get().hydrateWorkspaces();
      set({ activeWorkspaceId: ws.id, activeConversationId: conv.record.id, error: null });
      return conv.record.id;
    } catch (e) {
      set({ error: formatIpcError(e) });
      return null;
    }
  },

  selectWorkspace: async (workspaceId) => {
    const list = get().conversationsByWorkspace[workspaceId] ?? [];
    set({
      activeWorkspaceId: workspaceId,
      conversations: list,
      activeConversationId: list[0]?.record.id ?? null,
    });
    await get().refreshConversations('');
  },

  addWorkspaceViaDialog: async () => {
    try {
      const dir = await ipc.pickDirectory('Select Workspace or Git Worktree');
      if (!dir) return;
      const ws = await ipc.addWorkspace(dir);
      await get().hydrateWorkspaces();
      await get().selectWorkspace(ws.id);
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  removeWorkspace: async (workspaceId) => {
    try { await ipc.removeWorkspace(workspaceId); await get().hydrateWorkspaces(); }
    catch (e) { set({ error: formatIpcError(e) }); }
  },

  updateWorkspaceMode: async (workspaceId, mode) => {
    try {
      const updated = await ipc.updateWorkspacePermissionMode(workspaceId, mode);
      set((s) => ({ workspaces: s.workspaces.map((w) => (w.id === workspaceId ? updated : w)) }));
    } catch (e) { set({ error: formatIpcError(e) }); }
  },

  refreshConversations: async (query) => {
    const wsId = get().activeWorkspaceId;
    if (!wsId) return;
    const q = query !== undefined ? query : get().searchQuery;
    try {
      const conversations = await ipc.listConversations(wsId, q);
      const active = get().activeConversationId;
      const validActive = conversations.some((c) => c.record.id === active)
        ? active
        : conversations[0]?.record.id ?? null;
      set((s) => ({
        conversations,
        conversationsByWorkspace: { ...s.conversationsByWorkspace, [wsId]: conversations },
        activeConversationId: validActive,
        error: null,
      }));
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  refreshAllWorkspaceConversations: async (query) => {
    const q = query !== undefined ? query : get().searchQuery;
    try {
      const groups = await ipc.listAllWorkspaceConversations(q || undefined);
      const map: Record<string, ConversationSummary[]> = {};
      for (const ws of get().workspaces) map[ws.id] = [];
      for (const g of groups) map[g.workspace_id] = g.conversations;
      const wsId = get().activeWorkspaceId;
      const activeList = wsId ? map[wsId] ?? [] : [];
      const curActive = get().activeConversationId;
      const validActive =
        curActive && Object.values(map).some((list) => list.some((c) => c.record.id === curActive))
          ? curActive
          : activeList[0]?.record.id ?? null;
      set({
        conversationsByWorkspace: map,
        conversations: activeList,
        activeConversationId: validActive,
        error: null,
      });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  toggleWorkspaceCollapsed: (wsId) =>
    set((s) => ({ collapsedWorkspaces: { ...s.collapsedWorkspaces, [wsId]: !s.collapsedWorkspaces[wsId] } })),

  setAllWorkspacesCollapsed: (collapsed) =>
    set((s) => {
      const next: Record<string, boolean> = {};
      for (const ws of s.workspaces) next[ws.id] = collapsed;
      return { collapsedWorkspaces: next };
    }),

  selectProjectConversation: (wsId, convId) =>
    set((s) => ({
      activeWorkspaceId: wsId,
      activeConversationId: convId,
      conversations: s.conversationsByWorkspace[wsId] ?? [],
    })),

  createNewChat: async (modelId, workspaceId) => {
    const wsId = workspaceId ?? get().activeWorkspaceId;
    if (!wsId) return null;
    try {
      const created = await ipc.createConversation(wsId, modelId);
      set((s) => {
        const prevList = s.conversationsByWorkspace[wsId] ?? [];
        const nextList = [created, ...prevList];
        return {
          activeWorkspaceId: wsId,
          conversations: nextList,
          conversationsByWorkspace: { ...s.conversationsByWorkspace, [wsId]: nextList },
          collapsedWorkspaces: { ...s.collapsedWorkspaces, [wsId]: false },
          activeConversationId: created.record.id,
        };
      });
      return created.record.id;
    } catch (e) {
      set({ error: formatIpcError(e) });
      return null;
    }
  },

  selectConversation: (conversationId) => set({ activeConversationId: conversationId }),

  renameConversation: async (conversationId, title) => {
    try {
      const updated = await ipc.renameConversation(conversationId, title);
      set((s) => {
        const patch = (list: ConversationSummary[]) =>
          list.map((c) => (c.record.id === conversationId ? { ...c, record: updated } : c));
        const nextMap: Record<string, ConversationSummary[]> = {};
        for (const [k, v] of Object.entries(s.conversationsByWorkspace)) nextMap[k] = patch(v);
        return { conversations: patch(s.conversations), conversationsByWorkspace: nextMap };
      });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  forkConversation: async (conversationId, upToMessageId) => {
    try {
      const forked = await ipc.forkConversation(conversationId, upToMessageId);
      const wsId = forked.record.workspace_id;
      set((s) => {
        const prevList = s.conversationsByWorkspace[wsId] ?? [];
        const nextList = [forked, ...prevList];
        return {
          activeWorkspaceId: wsId,
          conversations: nextList,
          conversationsByWorkspace: { ...s.conversationsByWorkspace, [wsId]: nextList },
          collapsedWorkspaces: { ...s.collapsedWorkspaces, [wsId]: false },
          activeConversationId: forked.record.id,
        };
      });
      return forked.record.id;
    } catch (e) {
      set({ error: formatIpcError(e) });
      return null;
    }
  },

  archiveConversation: async (conversationId) => {
    try {
      const archivedId = await ipc.archiveConversation(conversationId);
      await get().refreshAllWorkspaceConversations();
      if (get().activeConversationId === conversationId) {
        set({ activeConversationId: null });
      }
      return archivedId;
    } catch (e) {
      set({ error: formatIpcError(e) });
      return null;
    }
  },

  recallArchivedConversation: async (conversationId) => {
    const restored = await ipc.recallArchivedConversation(conversationId.trim());
    const wsId = restored.record.workspace_id;
    set((s) => {
      const prevList = s.conversationsByWorkspace[wsId] ?? [];
      const deduped = prevList.filter((c) => c.record.id !== restored.record.id);
      const nextList = [restored, ...deduped];
      return {
        activeWorkspaceId: wsId,
        conversations: nextList,
        conversationsByWorkspace: { ...s.conversationsByWorkspace, [wsId]: nextList },
        collapsedWorkspaces: { ...s.collapsedWorkspaces, [wsId]: false },
        activeConversationId: restored.record.id,
        error: null,
      };
    });
    return restored.record.id;
  },

  deleteConversation: async (conversationId) => {
    try { await ipc.deleteConversation(conversationId); await get().refreshAllWorkspaceConversations(); }
    catch (e) { set({ error: formatIpcError(e) }); }
  },

  setSearchQuery: (q) => {
    set({ searchQuery: q });
    void get().refreshAllWorkspaceConversations(q);
  },

  toggleLeftSidebar: () => set((s) => ({ leftSidebarOpen: !s.leftSidebarOpen })),
  setRightPanelOpen: (open) => set({ rightPanelOpen: open }),
  setLeftWidth: (w) => set({ leftWidth: Math.min(380, Math.max(200, w)) }),
  setRightWidth: (w) => set({ rightWidth: Math.min(680, Math.max(320, w)) }),
  setProjectSettingsOpen: (open) => set({ projectSettingsOpen: open }),
}));
