import { useEffect, useRef, useState } from 'react';
import {
  Archive,
  BookOpen,
  Minimize2,
  MoreVertical,
  PanelLeft,
  PanelRight,
  Pencil,
  SlidersHorizontal,
  Trash2,
} from 'lucide-react';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { ArchivedIdModal } from '../sidebar/ArchiveModals';

interface CenterHeaderProps {
  projectName: string | null;
  conversationTitle: string | null;
  conversationId: string | null;
  onCompact: () => void;
}

export function CenterHeader({
  projectName,
  conversationTitle,
  conversationId,
  onCompact,
}: CenterHeaderProps) {
  const {
    leftSidebarOpen,
    rightPanelOpen,
    toggleLeftSidebar,
    setRightPanelOpen,
    setProjectSettingsOpen,
    renameConversation,
    archiveConversation,
    deleteConversation,
  } = useWorkbenchStore();
  const setRightTab = useBrainPanelStore((s) => s.setActiveTab);

  const [menuOpen, setMenuOpen] = useState(false);
  const [archivedModalId, setArchivedModalId] = useState<string | null>(null);
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!menuOpen) return;
    const onDown = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) setMenuOpen(false);
    };
    window.addEventListener('mousedown', onDown);
    return () => window.removeEventListener('mousedown', onDown);
  }, [menuOpen]);

  const handleRename = () => {
    setMenuOpen(false);
    if (!conversationId) return;
    const next = window.prompt('Rename conversation', conversationTitle ?? '');
    if (next && next.trim()) void renameConversation(conversationId, next.trim());
  };

  return (
    <header className="flex h-12 shrink-0 items-center justify-between border-b border-[#262c36] px-4">
      <div className="flex min-w-0 items-center gap-2">
        {!leftSidebarOpen && (
          <button
            type="button"
            onClick={toggleLeftSidebar}
            className="rounded-md p-1.5 text-slate-400 hover:bg-[#161b22] hover:text-slate-100"
            title="Show Sidebar (Ctrl+B)"
          >
            <PanelLeft className="h-4 w-4" />
          </button>
        )}
        <div className="flex min-w-0 items-center gap-1.5 text-sm">
          {projectName && (
            <>
              <span className="truncate font-medium text-slate-400">{projectName}</span>
              <span className="text-slate-600">/</span>
            </>
          )}
          <h1 className="truncate font-semibold text-slate-100">
            {conversationTitle ?? (projectName ? 'New Conversation' : 'CrustAgent')}
          </h1>
        </div>
      </div>

      <div className="flex items-center gap-1.5">
        <button
          type="button"
          onClick={() => {
            setRightTab('brain');
            setRightPanelOpen(true);
          }}
          className="inline-flex items-center gap-1.5 rounded-md border border-[#262c36] bg-[#131820] px-2.5 py-1 text-xs text-slate-300 transition hover:border-violet-400/50 hover:text-violet-200"
          title="Inspect Project Story & Global Promoted Memory"
        >
          <BookOpen className="h-3.5 w-3.5 text-violet-400" />
          Brain
        </button>

        <button
          type="button"
          onClick={() => setRightPanelOpen(!rightPanelOpen)}
          className="rounded-md p-1.5 text-slate-400 hover:bg-[#161b22] hover:text-slate-100"
          title="Toggle Right Panel (Ctrl+\)"
        >
          <PanelRight className="h-4 w-4" />
        </button>

        <div ref={menuRef} className="relative">
          <button
            type="button"
            onClick={() => setMenuOpen((v) => !v)}
            className="rounded-md p-1.5 text-slate-400 hover:bg-[#161b22] hover:text-slate-100"
            title="Conversation actions"
          >
            <MoreVertical className="h-4 w-4" />
          </button>
          {menuOpen && (
            <div className="absolute right-0 top-full z-30 mt-1 w-48 rounded-lg border border-[#262c36] bg-[#131820] py-1 shadow-xl">
              {conversationId && (
                <>
                  <button
                    type="button"
                    onClick={handleRename}
                    className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835]"
                  >
                    <Pencil className="h-3.5 w-3.5 text-slate-400" />
                    Rename Conversation
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      setMenuOpen(false);
                      onCompact();
                    }}
                    className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835]"
                  >
                    <Minimize2 className="h-3.5 w-3.5 text-slate-400" />
                    Compact Context
                  </button>
                </>
              )}
              {projectName && (
                <button
                  type="button"
                  onClick={() => {
                    setMenuOpen(false);
                    setProjectSettingsOpen(true);
                  }}
                  className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835]"
                >
                  <SlidersHorizontal className="h-3.5 w-3.5 text-slate-400" />
                  Project Settings
                </button>
              )}
              {conversationId && (
                <>
                  <button
                    type="button"
                    onClick={() => {
                      setMenuOpen(false);
                      void archiveConversation(conversationId).then((id) => {
                        if (id) setArchivedModalId(id);
                      });
                    }}
                    className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835]"
                  >
                    <Archive className="h-3.5 w-3.5 text-sky-400" />
                    Archive Conversation
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      setMenuOpen(false);
                      void deleteConversation(conversationId);
                    }}
                    className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-red-300 hover:bg-red-500/10"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                    Delete Permanently
                  </button>
                </>
              )}
            </div>
          )}
        </div>
      </div>
      {archivedModalId && (
        <ArchivedIdModal conversationId={archivedModalId} onClose={() => setArchivedModalId(null)} />
      )}
    </header>
  );
}
