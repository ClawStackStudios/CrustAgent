import { useState } from 'react';
import {
  Clock,
  Cpu,
  History,
  MessageSquarePlus,
  PanelLeftClose,
  Settings,
  ShieldCheck,
  Zap,
} from 'lucide-react';
import { useAutomationsStore } from '../../state/useAutomationsStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { StatusPill } from '../shared/StatusPill';
import { ProjectTree } from './ProjectTree';

export function LeftSidebar() {
  const {
    workspaces,
    activeWorkspaceId,
    createNewChat,
    toggleLeftSidebar,
    setSearchQuery,
    searchQuery,
  } = useWorkbenchStore();
  const { openModal, settings } = useSettingsStore();
  const automationsOpen = useAutomationsStore((s) => s.viewOpen);
  const setAutomationsOpen = useAutomationsStore((s) => s.setViewOpen);
  const [filterOpen, setFilterOpen] = useState(false);

  const activeWs = workspaces.find((w) => w.id === activeWorkspaceId) ?? null;
  const effectiveMode = activeWs?.effective_permission_mode ?? settings.global_permission_mode;
  const classifierMode = settings.classifier_mode ?? 'manual';

  return (
    <aside className="flex h-full flex-col border-r border-[#262c36] bg-[#131820] select-none">
      {/* Brand header */}
      <div className="flex items-center justify-between border-b border-[#262c36] px-3.5 py-2.5">
        <div className="flex items-center gap-2">
          <div className="flex h-6 w-6 items-center justify-center rounded-md bg-sky-500/15 text-sky-400 ring-1 ring-sky-400/30">
            <ShieldCheck className="h-3.5 w-3.5" />
          </div>
          <span className="text-sm font-semibold tracking-tight text-slate-100">CrustAgent</span>
        </div>
        <button
          type="button"
          onClick={toggleLeftSidebar}
          className="rounded-md p-1.5 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
          title="Collapse Sidebar (Ctrl+B)"
        >
          <PanelLeftClose className="h-4 w-4" />
        </button>
      </div>

      {/* Quick actions */}
      <div className="space-y-1.5 border-b border-[#262c36] p-2.5">
        <button
          type="button"
          disabled={!activeWorkspaceId}
          onClick={() => {
            setAutomationsOpen(false);
            void createNewChat(settings.default_model_id);
          }}
          className="flex w-full items-center justify-center gap-1.5 rounded-lg border border-[#262c36] bg-[#161b22] px-3 py-2 text-xs font-medium text-slate-100 transition hover:border-sky-400/40 hover:bg-[#1c2330] disabled:opacity-40"
        >
          <MessageSquarePlus className="h-3.5 w-3.5 text-sky-400" />
          New Conversation
        </button>
        <button
          type="button"
          onClick={() => setAutomationsOpen(!automationsOpen)}
          className={`flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-xs transition ${
            automationsOpen
              ? 'bg-[#212835] text-sky-300'
              : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
          }`}
        >
          <Clock className="h-3.5 w-3.5 shrink-0" />
          Automations
        </button>
        <button
          type="button"
          onClick={() => {
            if (filterOpen && searchQuery) setSearchQuery('');
            setFilterOpen((v) => !v);
          }}
          className={`flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-xs transition ${
            filterOpen || searchQuery
              ? 'bg-[#212835] text-sky-300'
              : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
          }`}
        >
          <History className="h-3.5 w-3.5 shrink-0" />
          Conversation History
        </button>
      </div>

      {/* Nested Projects > Chats Tree */}
      <ProjectTree filterOpen={filterOpen} onToggleFilter={setFilterOpen} />

      {/* Bottom status strip: Secure/Turbo + Auto/Manual + Settings */}
      <div className="flex items-center justify-between gap-1.5 border-t border-[#262c36] px-2.5 py-2.5">
        <div className="flex min-w-0 items-center gap-1.5">
          <button
            type="button"
            onClick={() => openModal('general')}
            className="transition hover:opacity-90"
            title="Configure Request Review / Default / Turbo permission preset"
          >
            {effectiveMode === 'request_review' ? (
              <StatusPill tone="cyan">
                <ShieldCheck className="h-3 w-3" />
                Review
              </StatusPill>
            ) : effectiveMode === 'secure' ? (
              <StatusPill tone="emerald">
                <ShieldCheck className="h-3 w-3" />
                Default
              </StatusPill>
            ) : (
              <StatusPill tone="amber">
                <Zap className="h-3 w-3" />
                Turbo
              </StatusPill>
            )}
          </button>

          <button
            type="button"
            onClick={() => openModal('permissions')}
            className="transition hover:opacity-90"
            title="Configure Auto / Manual classifier gate"
          >
            <StatusPill tone={classifierMode === 'auto' ? 'cyan' : 'slate'}>
              <Cpu className="h-3 w-3" />
              {classifierMode === 'auto' ? 'Auto' : 'Manual'}
            </StatusPill>
          </button>
        </div>

        <button
          type="button"
          onClick={() => openModal('openrouter')}
          className="shrink-0 rounded-md p-1.5 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
          title="Settings (Ctrl+,)"
        >
          <Settings className="h-4 w-4" />
        </button>
      </div>
    </aside>
  );
}
