import { useState } from 'react';
import {
  ChevronDown,
  ChevronRight,
  Folder,
  FolderOpen,
  FolderPlus,
  MessageSquarePlus,
  Settings2,
} from 'lucide-react';
import { useArchiveStore } from '../../state/useArchiveStore';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { ArchiveUndoBar } from './ArchiveUndoBar';
import { ProjectTreeChatRow } from './ProjectTreeChatRow';
import { ProjectTreeHeader } from './ProjectTreeHeader';

export function formatRelativeTime(iso: string): string {
  const ts = Date.parse(iso);
  if (Number.isNaN(ts)) return '';
  const diffSec = Math.max(0, Math.floor((Date.now() - ts) / 1000));
  if (diffSec < 60) return 'now';
  const mins = Math.floor(diffSec / 60);
  if (mins < 60) return `${mins}m`;
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return `${hrs}h`;
  const days = Math.floor(hrs / 24);
  if (days < 30) return `${days}d`;
  const months = Math.floor(days / 30);
  return `${months}mo`;
}

interface ProjectTreeProps {
  filterOpen?: boolean;
  onToggleFilter?: (open: boolean) => void;
}

export function ProjectTree({ filterOpen: externalFilterOpen, onToggleFilter }: ProjectTreeProps) {
  const {
    workspaces,
    activeWorkspaceId,
    conversationsByWorkspace,
    collapsedWorkspaces,
    activeConversationId,
    searchQuery,
    addWorkspaceViaDialog,
    toggleWorkspaceCollapsed,
    setAllWorkspacesCollapsed,
    selectProjectConversation,
    createNewChat,
    renameConversation,
    deleteConversation,
    setSearchQuery,
    setProjectSettingsOpen,
  } = useWorkbenchStore();
  const {
    viewMode,
    archivedByWorkspace,
    setViewMode,
    refreshArchived,
    archiveWithUndo,
    restoreArchived,
  } = useArchiveStore();
  const defaultModelId = useSettingsStore((s) => s.settings.default_model_id);
  const liveTurns = useChatStreamStore((s) => s.liveTurnsByConv);
  const pendingGates = useChatStreamStore((s) => s.pendingGatesByConv);
  const [localFilterOpen, setLocalFilterOpen] = useState(false);

  const isArchivedMode = viewMode === 'archived';
  const showFilter = externalFilterOpen ?? localFilterOpen;
  const setShowFilter = onToggleFilter ?? setLocalFilterOpen;
  const allCollapsed = workspaces.length > 0 && workspaces.every((w) => collapsedWorkspaces[w.id]);
  const mapByWs = isArchivedMode ? archivedByWorkspace : conversationsByWorkspace;
  const visibleWorkspaces = isArchivedMode
    ? workspaces.filter((ws) => (archivedByWorkspace[ws.id] ?? []).length > 0)
    : workspaces;

  const handleSearchChange = (q: string) => {
    setSearchQuery(q);
    if (isArchivedMode) void refreshArchived(q);
  };

  const handleDelete = (cid: string) => {
    void deleteConversation(cid).then(() => {
      if (isArchivedMode) void refreshArchived(searchQuery);
    });
  };

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <ProjectTreeHeader
        isArchivedMode={isArchivedMode}
        showFilter={showFilter}
        searchQuery={searchQuery}
        allCollapsed={allCollapsed}
        onSetViewMode={setViewMode}
        onToggleFilter={() => {
          if (showFilter && searchQuery) handleSearchChange('');
          setShowFilter(!showFilter);
        }}
        onSearchChange={handleSearchChange}
        onAddWorkspace={() => void addWorkspaceViaDialog()}
        onToggleCollapseAll={() => setAllWorkspacesCollapsed(!allCollapsed)}
      />

      <ArchiveUndoBar />

      {/* Nested Projects > Chats list */}
      <div className="min-h-0 flex-1 space-y-1 overflow-y-auto px-2 pb-2">
        {!isArchivedMode && workspaces.length === 0 ? (
          <button
            type="button"
            onClick={() => void addWorkspaceViaDialog()}
            className="mt-1 flex w-full items-center justify-center gap-1.5 rounded-2xl border border-dashed border-[#262c36] bg-[#0d1117] px-3 py-2.5 text-xs font-medium text-sky-300 transition hover:border-sky-400/50"
          >
            <FolderPlus className="h-3.5 w-3.5" />
            Add Project Folder
          </button>
        ) : isArchivedMode && visibleWorkspaces.length === 0 ? (
          <div className="px-3 py-8 text-center text-xs text-slate-500">
            No archived conversations.
          </div>
        ) : (
          visibleWorkspaces.map((ws) => {
            const collapsed = Boolean(collapsedWorkspaces[ws.id]);
            const chats = mapByWs[ws.id] ?? [];
            const isActiveWs = ws.id === activeWorkspaceId;
            const branchTip = ws.git_branch ? `${ws.root_path} (${ws.git_branch})` : ws.root_path;

            return (
              <div key={ws.id} className="space-y-0.5">
                <div
                  onClick={() => toggleWorkspaceCollapsed(ws.id)}
                  title={branchTip}
                  className={`group flex cursor-pointer items-center justify-between rounded-md px-1.5 py-1.5 text-xs transition ${
                    isActiveWs
                      ? 'text-slate-100 hover:bg-[#191f2a]'
                      : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
                  }`}
                >
                  <div className="flex min-w-0 items-center gap-1.5">
                    {collapsed ? (
                      <ChevronRight className="h-3 w-3 shrink-0 text-slate-500" />
                    ) : (
                      <ChevronDown className="h-3 w-3 shrink-0 text-slate-500" />
                    )}
                    {collapsed ? (
                      <Folder className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                    ) : (
                      <FolderOpen className="h-3.5 w-3.5 shrink-0 text-sky-400/80" />
                    )}
                    <span className="truncate font-medium">{ws.name}</span>
                  </div>
                  {!isArchivedMode && (
                    <div className="flex shrink-0 items-center gap-0.5 opacity-0 transition group-hover:opacity-100">
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          void createNewChat(defaultModelId, ws.id);
                        }}
                        className="rounded-full p-1 text-slate-400 hover:bg-[#262c36] hover:text-sky-300"
                        title={`New chat in ${ws.name}`}
                      >
                        <MessageSquarePlus className="h-3 w-3" />
                      </button>
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          setProjectSettingsOpen(true);
                        }}
                        className="rounded-full p-1 text-slate-400 hover:bg-[#262c36] hover:text-slate-100"
                        title={`Project settings (${ws.name})`}
                      >
                        <Settings2 className="h-3 w-3" />
                      </button>
                    </div>
                  )}
                </div>

                {!collapsed && (
                  <div className="ml-3 space-y-0.5 border-l border-[#262c36]/70 pl-2">
                    {chats.length === 0 ? (
                      <div className="px-2 py-1 text-[11px] text-slate-600">No conversations</div>
                    ) : (
                      chats.map((item) => {
                        const cid = item.record.id;
                        const active = cid === activeConversationId;
                        const isStreaming = item.has_active_turn || Boolean(liveTurns[cid]);
                        const gateCount = Math.max(
                          item.pending_gate_count,
                          pendingGates[cid]?.length ?? 0,
                        );
                        return (
                          <ProjectTreeChatRow
                            key={cid}
                            item={item}
                            mode={viewMode}
                            active={active}
                            isStreaming={isStreaming}
                            gateCount={gateCount}
                            relTime={formatRelativeTime(item.record.updated_at)}
                            onSelect={() => selectProjectConversation(ws.id, cid)}
                            onRename={(nextTitle) => void renameConversation(cid, nextTitle)}
                            onArchive={() => void archiveWithUndo(cid, item.record.title)}
                            onRestore={() => void restoreArchived(cid)}
                            onDelete={() => handleDelete(cid)}
                          />
                        );
                      })
                    )}
                  </div>
                )}
              </div>
            );
          })
        )}
      </div>
    </div>
  );
}
