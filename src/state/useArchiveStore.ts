import { create } from 'zustand';
import { formatIpcError, ipc } from '../lib/ipc';
import type { ConversationSummary } from '../lib/types';
import { useWorkbenchStore } from './useWorkbenchStore';

export type SidebarViewMode = 'active' | 'archived';

interface LastArchivedEntry {
  id: string;
  title: string;
}

interface ArchiveState {
  viewMode: SidebarViewMode;
  archivedByWorkspace: Record<string, ConversationSummary[]>;
  lastArchived: LastArchivedEntry | null;
  setViewMode: (mode: SidebarViewMode) => void;
  refreshArchived: (query?: string) => Promise<void>;
  archiveWithUndo: (conversationId: string, title: string) => Promise<void>;
  restoreArchived: (conversationId: string) => Promise<void>;
  clearLastArchived: () => void;
  isArchived: (conversationId: string | null) => boolean;
}

let undoTimer: number | null = null;

function clearUndoTimer() {
  if (undoTimer !== null && typeof window !== 'undefined') {
    window.clearTimeout(undoTimer);
    undoTimer = null;
  }
}

export const useArchiveStore = create<ArchiveState>((set, get) => ({
  viewMode: 'active',
  archivedByWorkspace: {},
  lastArchived: null,

  setViewMode: (mode) => {
    set({ viewMode: mode });
    const q = useWorkbenchStore.getState().searchQuery;
    if (mode === 'archived') {
      void get().refreshArchived(q);
    } else {
      void useWorkbenchStore.getState().refreshAllWorkspaceConversations(q);
    }
  },

  refreshArchived: async (query) => {
    try {
      const groups = await ipc.listArchivedWorkspaceConversations(query);
      const map: Record<string, ConversationSummary[]> = {};
      for (const g of groups) {
        map[g.workspace_id] = g.conversations;
      }
      set({ archivedByWorkspace: map });
    } catch (e) {
      useWorkbenchStore.setState({ error: formatIpcError(e) });
    }
  },

  archiveWithUndo: async (conversationId, title) => {
    const wb = useWorkbenchStore.getState();
    const ok = await wb.archiveConversation(conversationId);
    if (!ok) return;
    clearUndoTimer();
    set({ lastArchived: { id: conversationId, title: title || 'Chat' } });
    if (typeof window !== 'undefined') {
      undoTimer = window.setTimeout(() => {
        set((s) => (s.lastArchived?.id === conversationId ? { lastArchived: null } : s));
        undoTimer = null;
      }, 6000);
    }
    void get().refreshArchived(wb.searchQuery);
  },

  restoreArchived: async (conversationId) => {
    try {
      const wb = useWorkbenchStore.getState();
      await wb.recallArchivedConversation(conversationId);
      clearUndoTimer();
      set((s) => ({
        lastArchived: s.lastArchived?.id === conversationId ? null : s.lastArchived,
      }));
      await get().refreshArchived(wb.searchQuery);
      await wb.refreshAllWorkspaceConversations(wb.searchQuery);
    } catch (e) {
      useWorkbenchStore.setState({ error: formatIpcError(e) });
    }
  },

  clearLastArchived: () => {
    clearUndoTimer();
    set({ lastArchived: null });
  },

  isArchived: (conversationId) => {
    if (!conversationId) return false;
    const map = get().archivedByWorkspace;
    for (const list of Object.values(map)) {
      if (list.some((item) => item.record.id === conversationId)) return true;
    }
    return false;
  },
}));
