import {
  Clock,
  Cpu,
  Globe,
  MessageSquarePlus,
  MessagesSquare,
  PanelLeft,
  PanelLeftClose,
  Search,
  Settings,
  ShieldCheck,
  Zap,
} from 'lucide-react';
import { useAutomationsStore } from '../../state/useAutomationsStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

interface LeftIconRailProps {
  panelOpen: boolean;
  filterOpen: boolean;
  onTogglePanel: () => void;
  onOpenChats: () => void;
  onToggleFilter: () => void;
  onPeekStart: () => void;
  onPeekEnd: () => void;
}

export function LeftIconRail({
  panelOpen,
  filterOpen,
  onTogglePanel,
  onOpenChats,
  onToggleFilter,
  onPeekStart,
  onPeekEnd,
}: LeftIconRailProps) {
  const { workspaces, activeWorkspaceId, createNewChat, openGlobalSession } = useWorkbenchStore();
  const { openModal, settings } = useSettingsStore();
  const automationsOpen = useAutomationsStore((s) => s.viewOpen);
  const setAutomationsOpen = useAutomationsStore((s) => s.setViewOpen);

  const activeWs = workspaces.find((w) => w.id === activeWorkspaceId) ?? null;
  const effectiveMode = activeWs?.effective_permission_mode ?? settings.global_permission_mode;
  const classifierMode = settings.classifier_mode ?? 'manual';

  const modeDotClass = effectiveMode === 'turbo' ? 'bg-amber-400' : 'bg-emerald-400';
  const modeLabel = effectiveMode === 'turbo' ? 'Turbo' : 'Default';

  const railBtn = (active: boolean) =>
    `flex h-9 w-9 items-center justify-center rounded-lg transition focus-visible:outline-1 focus-visible:outline-offset-[-2px] focus-visible:outline-sky-400/60 ${
      active
        ? 'bg-[#1f2838] text-sky-300 ring-1 ring-sky-400/25'
        : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-100'
    }`;

  return (
    <nav
      aria-label="Workspace navigation"
      className="flex h-full w-[52px] shrink-0 flex-col items-center border-r border-[#262c36] bg-[#0f141c] select-none"
    >
      {/* Top brand cell aligned to shared 48px header rhythm */}
      <div className="flex h-12 w-full shrink-0 items-center justify-center border-b border-[#262c36]">
        <div
          title="CrustAgent"
          className="flex h-7 w-7 items-center justify-center rounded-lg bg-sky-500/15 text-sky-400 ring-1 ring-sky-400/30"
        >
          <ShieldCheck className="h-4 w-4" />
        </div>
      </div>

      {/* Primary navigation icons */}
      <div className="flex flex-1 flex-col items-center gap-2 py-2.5">
        <button
          type="button"
          disabled={!activeWorkspaceId || Boolean(activeWs?.is_global)}
          onClick={() => {
            setAutomationsOpen(false);
            void createNewChat(settings.default_model_id);
          }}
          title={activeWs?.is_global ? 'Global Session keeps one active thread at a time (archive it to start fresh)' : 'New Conversation (Ctrl+N)'}
          aria-label="New Conversation"
          className="flex h-9 w-9 items-center justify-center rounded-lg border border-[#262c36] bg-[#161b22] text-sky-400 transition hover:border-sky-400/40 hover:bg-[#1c2330] disabled:opacity-40"
        >
          <MessageSquarePlus className="h-[18px] w-[18px]" />
        </button>

        <button
          type="button"
          onClick={() => {
            setAutomationsOpen(false);
            void openGlobalSession(settings.default_model_id);
          }}
          title="Global Session (/interview, reflection & cross-project synthesis)"
          aria-label="Global Session"
          className={railBtn(Boolean(activeWs?.is_global) && !automationsOpen)}
        >
          <Globe className="h-[18px] w-[18px]" />
        </button>

        <button
          type="button"
          onClick={onOpenChats}
          onPointerEnter={onPeekStart}
          onPointerLeave={onPeekEnd}
          title={panelOpen ? 'Projects & Chats' : 'Projects & Chats (hover to peek)'}
          aria-label="Projects and Chats"
          className={railBtn(panelOpen && !automationsOpen)}
        >
          <MessagesSquare className="h-[18px] w-[18px]" />
        </button>

        <button
          type="button"
          onClick={() => setAutomationsOpen(!automationsOpen)}
          title="Automations"
          aria-label="Automations"
          className={railBtn(automationsOpen)}
        >
          <Clock className="h-[18px] w-[18px]" />
        </button>

        <button
          type="button"
          onClick={onToggleFilter}
          title="Search Conversation History"
          aria-label="Search Conversation History"
          className={railBtn(panelOpen && filterOpen)}
        >
          <Search className="h-[18px] w-[18px]" />
        </button>
      </div>

      {/* Bottom status dots & controls */}
      <div className="flex w-full shrink-0 flex-col items-center gap-1.5 border-t border-[#262c36] py-2.5">
        <button
          type="button"
          onClick={() => openModal('general')}
          title={`Permission mode: ${modeLabel} (click to configure)`}
          aria-label={`Permission mode: ${modeLabel}`}
          className="relative flex h-8 w-8 items-center justify-center rounded-lg text-slate-400 transition hover:bg-[#191f2a] hover:text-slate-100"
        >
          {effectiveMode === 'turbo' ? (
            <Zap className="h-3.5 w-3.5 text-amber-400" />
          ) : (
            <ShieldCheck className="h-3.5 w-3.5" />
          )}
          <span
            aria-hidden="true"
            className={`absolute bottom-1.5 right-1.5 h-1.5 w-1.5 rounded-full ${modeDotClass}`}
          />
        </button>

        <button
          type="button"
          onClick={() => openModal('permissions')}
          title={`Classifier gate: ${classifierMode === 'auto' ? 'Auto' : 'Manual'}`}
          aria-label={`Classifier gate: ${classifierMode === 'auto' ? 'Auto' : 'Manual'}`}
          className="relative flex h-8 w-8 items-center justify-center rounded-lg text-slate-400 transition hover:bg-[#191f2a] hover:text-slate-100"
        >
          <Cpu className="h-3.5 w-3.5" />
          <span
            aria-hidden="true"
            className={`absolute bottom-1.5 right-1.5 h-1.5 w-1.5 rounded-full ${
              classifierMode === 'auto' ? 'bg-cyan-400' : 'bg-slate-500'
            }`}
          />
        </button>

        <button
          type="button"
          onClick={onTogglePanel}
          title={panelOpen ? 'Collapse Sidebar (Ctrl+B)' : 'Expand Sidebar (Ctrl+B)'}
          aria-label={panelOpen ? 'Collapse Sidebar' : 'Expand Sidebar'}
          className="flex h-8 w-8 items-center justify-center rounded-lg text-slate-400 transition hover:bg-[#191f2a] hover:text-slate-100"
        >
          {panelOpen ? <PanelLeftClose className="h-4 w-4" /> : <PanelLeft className="h-4 w-4" />}
        </button>

        <button
          type="button"
          onClick={() => openModal('openrouter')}
          title="Settings (Ctrl+,)"
          aria-label="Settings"
          className="flex h-8 w-8 items-center justify-center rounded-lg text-slate-400 transition hover:bg-[#191f2a] hover:text-slate-100"
        >
          <Settings className="h-4 w-4" />
        </button>
      </div>
    </nav>
  );
}
