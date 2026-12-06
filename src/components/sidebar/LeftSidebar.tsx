import {
  FolderPlus,
  GitBranch,
  MessageSquarePlus,
  Search,
  Settings,
  ShieldCheck,
  SlidersHorizontal,
  Trash2,
  Zap,
} from 'lucide-react';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { StatusPill } from '../shared/StatusPill';

export function LeftSidebar() {
  const {
    workspaces,
    activeWorkspaceId,
    conversations,
    activeConversationId,
    searchQuery,
    selectWorkspace,
    addWorkspaceViaDialog,
    createNewChat,
    selectConversation,
    deleteConversation,
    setSearchQuery,
    setProjectSettingsOpen,
  } = useWorkbenchStore();
  const { openModal, settings } = useSettingsStore();
  const liveTurns = useChatStreamStore((s) => s.liveTurnsByConv);
  const pendingGates = useChatStreamStore((s) => s.pendingGatesByConv);

  const activeWs = workspaces.find((w) => w.id === activeWorkspaceId) ?? null;
  const effectiveMode = activeWs?.effective_permission_mode ?? settings.global_permission_mode;

  return (
    <aside className="flex h-full flex-col border-r border-[#262c36] bg-[#131820] select-none">
      {/* Brand header */}
      <div className="flex items-center justify-between border-b border-[#262c36] px-3.5 py-3">
        <div className="flex items-center gap-2">
          <div className="flex h-6 w-6 items-center justify-center rounded-md bg-sky-500/15 text-sky-400 ring-1 ring-sky-400/30">
            <ShieldCheck className="h-3.5 w-3.5" />
          </div>
          <span className="text-sm font-semibold tracking-tight text-slate-100">CrustAgent</span>
        </div>
        <button
          type="button"
          onClick={() => void addWorkspaceViaDialog()}
          className="rounded-md p-1.5 text-slate-400 transition hover:bg-[#212835] hover:text-sky-300"
          title="Add workspace or Git worktree"
        >
          <FolderPlus className="h-4 w-4" />
        </button>
      </div>

      {/* Workspace selector */}
      <div className="space-y-2 border-b border-[#262c36] p-3">
        {workspaces.length > 0 ? (
          <div className="space-y-2">
            <div className="flex items-center gap-1.5">
              <select
                value={activeWorkspaceId ?? ''}
                onChange={(e) => void selectWorkspace(e.target.value)}
                className="min-w-0 flex-1 truncate rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs font-medium text-slate-100 focus:border-sky-400 focus:outline-none"
              >
                {workspaces.map((w) => (
                  <option key={w.id} value={w.id}>
                    {w.name} {w.is_worktree ? '(worktree)' : ''}
                  </option>
                ))}
              </select>
              <button
                type="button"
                onClick={() => setProjectSettingsOpen(true)}
                className="rounded-lg border border-[#262c36] bg-[#0d1117] p-1.5 text-slate-400 hover:border-sky-400/40 hover:text-slate-100"
                title="Workspace settings (mode, external dirs, prefixes)"
              >
                <SlidersHorizontal className="h-3.5 w-3.5" />
              </button>
            </div>
            {activeWs && (
              <div className="flex flex-wrap items-center gap-1.5">
                {activeWs.git_branch && (
                  <StatusPill tone="cyan">
                    <GitBranch className="h-3 w-3" />
                    {activeWs.git_branch}
                  </StatusPill>
                )}
                {activeWs.is_worktree && <StatusPill tone="violet">Worktree</StatusPill>}
                {activeWs.allowed_dirs_count > 0 && (
                  <StatusPill tone="slate">+{activeWs.allowed_dirs_count} ext</StatusPill>
                )}
              </div>
            )}
          </div>
        ) : (
          <button
            type="button"
            onClick={() => void addWorkspaceViaDialog()}
            className="flex w-full items-center justify-center gap-1.5 rounded-lg border border-dashed border-[#262c36] bg-[#0d1117] px-3 py-2 text-xs font-medium text-sky-300 transition hover:border-sky-400/50"
          >
            <FolderPlus className="h-3.5 w-3.5" />
            Add Project Folder
          </button>
        )}

        <button
          type="button"
          disabled={!activeWorkspaceId}
          onClick={() => void createNewChat(settings.default_model_id)}
          className="flex w-full items-center justify-center gap-1.5 rounded-lg border border-[#262c36] bg-[#161b22] px-3 py-2 text-xs font-medium text-slate-100 transition hover:border-sky-400/40 hover:bg-[#1c2330] disabled:opacity-40"
        >
          <MessageSquarePlus className="h-3.5 w-3.5 text-sky-400" />
          New Chat
        </button>
      </div>

      {/* Conversation search + list */}
      <div className="p-2.5">
        <div className="relative">
          <Search className="pointer-events-none absolute left-2.5 top-2 h-3.5 w-3.5 text-slate-500" />
          <input
            type="text"
            value={searchQuery}
            onChange={(e) => setSearchQuery(e.target.value)}
            placeholder="Search chats..."
            className="w-full rounded-md border border-[#262c36] bg-[#0d1117] py-1.5 pl-8 pr-2.5 text-xs text-slate-200 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
          />
        </div>
      </div>

      <div className="min-h-0 flex-1 space-y-0.5 overflow-y-auto px-2 pb-2">
        {conversations.map((item) => {
          const cid = item.record.id;
          const active = cid === activeConversationId;
          const isStreaming = item.has_active_turn || Boolean(liveTurns[cid]);
          const gateCount = Math.max(
            item.pending_gate_count,
            pendingGates[cid]?.length ?? 0,
          );
          return (
            <div
              key={cid}
              onClick={() => selectConversation(cid)}
              className={`group flex cursor-pointer items-center justify-between rounded-lg px-2.5 py-2 text-xs transition ${
                active
                  ? 'bg-[#212835] text-slate-100'
                  : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
              }`}
            >
              <div className="flex min-w-0 items-center gap-2">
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
                ) : null}
                <span className="truncate">{item.record.title}</span>
              </div>
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  void deleteConversation(cid);
                }}
                className="ml-1 rounded p-1 text-slate-500 opacity-0 transition hover:bg-red-500/15 hover:text-red-300 group-hover:opacity-100"
                title="Delete chat"
              >
                <Trash2 className="h-3 w-3" />
              </button>
            </div>
          );
        })}
      </div>

      {/* Bottom status strip */}
      <div className="flex items-center justify-between border-t border-[#262c36] px-3 py-2.5">
        <button
          type="button"
          onClick={() => openModal('permissions')}
          className="transition hover:opacity-90"
          title="Configure Secure / Turbo mode"
        >
          {effectiveMode === 'secure' ? (
            <StatusPill tone="emerald">
              <ShieldCheck className="h-3 w-3" />
              Secure Mode
            </StatusPill>
          ) : (
            <StatusPill tone="amber">
              <Zap className="h-3 w-3" />
              Turbo Mode
            </StatusPill>
          )}
        </button>

        <button
          type="button"
          onClick={() => openModal('openrouter')}
          className="rounded-md p-1.5 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
          title="Settings (Ctrl+,)"
        >
          <Settings className="h-4 w-4" />
        </button>
      </div>
    </aside>
  );
}
