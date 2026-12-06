import { create } from 'zustand';
import { formatIpcError, ipc } from '../lib/ipc';
import type { ConversationSummary, PermissionMode, WorkspaceSummary } from '../lib/types';

interface WorkbenchState {
  workspaces: WorkspaceSummary[];
  activeWorkspaceId: string | null;
  conversations: ConversationSummary[];
  activeConversationId: string | null;
  searchQuery: string;
  leftSidebarOpen: boolean;
  rightPanelOpen: boolean;
  leftWidth: number;
  rightWidth: number;
  projectSettingsOpen: boolean;
  error: string | null;

  hydrateWorkspaces: () => Promise<void>;
  selectWorkspace: (workspaceId: string) => Promise<void>;
  addWorkspaceViaDialog: () => Promise<void>;
  removeWorkspace: (workspaceId: string) => Promise<void>;
  updateWorkspaceMode: (workspaceId: string, mode: PermissionMode | null) => Promise<void>;
  refreshConversations: (query?: string) => Promise<void>;
  createNewChat: (modelId?: string | null) => Promise<string | null>;
  selectConversation: (conversationId: string | null) => void;
  renameConversation: (conversationId: string, title: string) => Promise<void>;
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
      if (activeWorkspaceId) {
        await get().refreshConversations();
      } else {
        set({ conversations: [], activeConversationId: null });
      }
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  selectWorkspace: async (workspaceId) => {
    set({ activeWorkspaceId: workspaceId, activeConversationId: null, searchQuery: '' });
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
    try {
      await ipc.removeWorkspace(workspaceId);
      await get().hydrateWorkspaces();
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  updateWorkspaceMode: async (workspaceId, mode) => {
    try {
      const updated = await ipc.updateWorkspacePermissionMode(workspaceId, mode);
      set((s) => ({
        workspaces: s.workspaces.map((w) => (w.id === workspaceId ? updated : w)),
      }));
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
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
      set({ conversations, activeConversationId: validActive, error: null });
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  createNewChat: async (modelId) => {
    const wsId = get().activeWorkspaceId;
    if (!wsId) return null;
    try {
      const created = await ipc.createConversation(wsId, modelId);
      set((s) => ({
        conversations: [created, ...s.conversations],
        activeConversationId: created.record.id,
      }));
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
      set((s) => ({
        conversations: s.conversations.map((c) =>
          c.record.id === conversationId ? { ...c, record: updated } : c,
        ),
      }));
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  deleteConversation: async (conversationId) => {
    try {
      await ipc.deleteConversation(conversationId);
      await get().refreshConversations();
    } catch (e) {
      set({ error: formatIpcError(e) });
    }
  },

  setSearchQuery: (q) => {
    set({ searchQuery: q });
    void get().refreshConversations(q);
  },

  toggleLeftSidebar: () => set((s) => ({ leftSidebarOpen: !s.leftSidebarOpen })),
  setRightPanelOpen: (open) => set({ rightPanelOpen: open }),
  setLeftWidth: (w) => set({ leftWidth: Math.min(380, Math.max(200, w)) }),
  setRightWidth: (w) => set({ rightWidth: Math.min(680, Math.max(320, w)) }),
  setProjectSettingsOpen: (open) => set({ projectSettingsOpen: open }),
}));
