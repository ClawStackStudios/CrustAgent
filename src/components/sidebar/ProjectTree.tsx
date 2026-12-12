import { useState } from 'react';
import {
  ChevronDown,
  ChevronRight,
  ChevronsDownUp,
  ChevronsUpDown,
  Folder,
  FolderOpen,
  FolderPlus,
  MessageSquarePlus,
  Search,
  Settings2,
  Trash2,
  X,
} from 'lucide-react';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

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
    deleteConversation,
    setSearchQuery,
    setProjectSettingsOpen,
  } = useWorkbenchStore();
  const defaultModelId = useSettingsStore((s) => s.settings.default_model_id);
  const liveTurns = useChatStreamStore((s) => s.liveTurnsByConv);
  const pendingGates = useChatStreamStore((s) => s.pendingGatesByConv);
  const [localFilterOpen, setLocalFilterOpen] = useState(false);

  const showFilter = externalFilterOpen ?? localFilterOpen;
  const setShowFilter = onToggleFilter ?? setLocalFilterOpen;
  const allCollapsed = workspaces.length > 0 && workspaces.every((w) => collapsedWorkspaces[w.id]);

  return (
    <div className="flex min-h-0 flex-1 flex-col">
      {/* Projects tree header */}
      <div className="flex items-center justify-between px-3 py-2">
        <span className="text-[11px] font-semibold uppercase tracking-wider text-slate-500">
          Projects
        </span>
        <div className="flex items-center gap-0.5">
          <button
            type="button"
            onClick={() => {
              if (showFilter && searchQuery) setSearchQuery('');
              setShowFilter(!showFilter);
            }}
            className={`rounded p-1 transition ${
              showFilter || searchQuery
                ? 'bg-[#212835] text-sky-300'
                : 'text-slate-500 hover:bg-[#1c2330] hover:text-slate-200'
            }`}
            title="Filter conversations"
          >
            <Search className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => void addWorkspaceViaDialog()}
            className="rounded p-1 text-slate-500 transition hover:bg-[#1c2330] hover:text-sky-300"
            title="Add workspace or Git worktree"
          >
            <FolderPlus className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => setAllWorkspacesCollapsed(!allCollapsed)}
            className="rounded p-1 text-slate-500 transition hover:bg-[#1c2330] hover:text-slate-200"
            title={allCollapsed ? 'Expand all projects' : 'Collapse all projects'}
          >
            {allCollapsed ? (
              <ChevronsUpDown className="h-3.5 w-3.5" />
            ) : (
              <ChevronsDownUp className="h-3.5 w-3.5" />
            )}
          </button>
        </div>
      </div>

      {(showFilter || searchQuery.length > 0) && (
        <div className="px-2.5 pb-2">
          <div className="relative">
            <Search className="pointer-events-none absolute left-2.5 top-2 h-3 w-3 text-slate-500" />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Filter chats across projects..."
              autoFocus
              className="w-full rounded-md border border-[#262c36] bg-[#0d1117] py-1.5 pl-7 pr-7 text-xs text-slate-200 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
            />
            {searchQuery && (
              <button
                type="button"
                onClick={() => setSearchQuery('')}
                className="absolute right-2 top-1.5 rounded p-0.5 text-slate-500 hover:text-slate-200"
                title="Clear filter"
              >
                <X className="h-3 w-3" />
              </button>
            )}
          </div>
        </div>
      )}

      {/* Nested Projects > Chats list */}
      <div className="min-h-0 flex-1 space-y-1 overflow-y-auto px-2 pb-2">
        {workspaces.length === 0 ? (
          <button
            type="button"
            onClick={() => void addWorkspaceViaDialog()}
            className="mt-1 flex w-full items-center justify-center gap-1.5 rounded-lg border border-dashed border-[#262c36] bg-[#0d1117] px-3 py-2.5 text-xs font-medium text-sky-300 transition hover:border-sky-400/50"
          >
            <FolderPlus className="h-3.5 w-3.5" />
            Add Project Folder
          </button>
        ) : (
          workspaces.map((ws) => {
            const collapsed = Boolean(collapsedWorkspaces[ws.id]);
            const chats = conversationsByWorkspace[ws.id] ?? [];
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
                      : 'text-slate-300 hover:bg-[#191f2a]'
                  }`}
                >
                  <div className="flex min-w-0 items-center gap-1.5">
                    {collapsed ? (
                      <ChevronRight className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                    ) : (
                      <ChevronDown className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                    )}
                    {collapsed ? (
                      <Folder className="h-3.5 w-3.5 shrink-0 text-sky-400/80" />
                    ) : (
                      <FolderOpen className="h-3.5 w-3.5 shrink-0 text-sky-400" />
                    )}
                    <span className="truncate font-medium">{ws.name}</span>
                  </div>

                  <div className="flex shrink-0 items-center gap-0.5 opacity-0 transition group-hover:opacity-100">
                    <button
                      type="button"
                      onClick={(e) => {
                        e.stopPropagation();
                        void createNewChat(defaultModelId, ws.id);
                      }}
                      className="rounded p-1 text-slate-400 hover:bg-[#262c36] hover:text-sky-300"
                      title={`New conversation in ${ws.name}`}
                    >
                      <MessageSquarePlus className="h-3 w-3" />
                    </button>
                    <button
                      type="button"
                      onClick={(e) => {
                        e.stopPropagation();
                        useWorkbenchStore.setState({ activeWorkspaceId: ws.id });
                        setProjectSettingsOpen(true);
                      }}
                      className="rounded p-1 text-slate-400 hover:bg-[#262c36] hover:text-slate-100"
                      title={`Project settings (${ws.name})`}
                    >
                      <Settings2 className="h-3 w-3" />
                    </button>
                  </div>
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
                        const relTime = formatRelativeTime(item.record.updated_at);

                        return (
                          <div
                            key={cid}
                            onClick={() => selectProjectConversation(ws.id, cid)}
                            className={`group/chat flex cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-xs transition ${
                              active
                                ? 'bg-[#212835] text-slate-100'
                                : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
                            }`}
                          >
                            <div className="flex min-w-0 items-center gap-1.5">
                              {gateCount > 0 ? (
                                <span
                                  className="h-2 w-2 shrink-0 animate-pulse rounded-full bg-amber-400"
                                  title="Waiting for permission gate"
                                />
                              ) : isStreaming ? (
                                <span
                                  className="h-2 w-2 shrink-0 animate-pulse rounded-full bg-sky-400"
                                  title="Turn active"
                                />
                              ) : item.record.goal_status === 'active' ? (
                                <span
                                  className="h-2 w-2 shrink-0 rounded-full bg-emerald-400"
                                  title="Active goal"
                                />
                              ) : null}
                              <span className="truncate">{item.record.title}</span>
                            </div>

                            <div className="ml-1.5 flex shrink-0 items-center">
                              <span className="text-[10px] text-slate-500 group-hover/chat:hidden">
                                {relTime}
                              </span>
                              <button
                                type="button"
                                onClick={(e) => {
                                  e.stopPropagation();
                                  void deleteConversation(cid);
                                }}
                                className="hidden rounded p-0.5 text-slate-500 hover:bg-red-500/15 hover:text-red-300 group-hover/chat:block"
                                title="Delete chat"
                              >
                                <Trash2 className="h-3 w-3" />
                              </button>
                            </div>
                          </div>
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
