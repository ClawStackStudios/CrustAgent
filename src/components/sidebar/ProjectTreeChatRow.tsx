import { useEffect, useRef, useState } from 'react';
import {
  Archive,
  ArchiveRestore,
  Copy,
  Hash,
  MoreVertical,
  Pencil,
  Trash2,
} from 'lucide-react';
import type { ConversationSummary } from '../../lib/types';

interface ProjectTreeChatRowProps {
  item: ConversationSummary;
  mode?: 'active' | 'archived';
  active: boolean;
  isStreaming: boolean;
  gateCount: number;
  relTime: string;
  onSelect: () => void;
  onRename: (nextTitle: string) => void;
  onArchive: () => void;
  onRestore: () => void;
  onDelete: () => void;
}

export function ProjectTreeChatRow({
  item,
  mode = 'active',
  active,
  isStreaming,
  gateCount,
  relTime,
  onSelect,
  onRename,
  onArchive,
  onRestore,
  onDelete,
}: ProjectTreeChatRowProps) {
  const [menuOpen, setMenuOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!menuOpen) return;
    const onDown = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setMenuOpen(false);
      }
    };
    window.addEventListener('mousedown', onDown);
    return () => window.removeEventListener('mousedown', onDown);
  }, [menuOpen]);

  const handleRename = () => {
    setMenuOpen(false);
    const next = window.prompt('Rename conversation', item.record.title);
    if (next && next.trim()) onRename(next.trim());
  };

  return (
    <div
      onClick={onSelect}
      className={`group/chat relative flex cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-xs transition ${
        active
          ? 'bg-[#212835] text-slate-100'
          : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
      }`}
    >
      <div className="flex min-w-0 items-center gap-1.5">
        {mode === 'active' && gateCount > 0 ? (
          <span
            className="h-2 w-2 shrink-0 animate-pulse rounded-full bg-amber-400"
            title="Waiting for permission gate"
          />
        ) : mode === 'active' && isStreaming ? (
          <span
            className="h-2 w-2 shrink-0 animate-pulse rounded-full bg-sky-400"
            title="Turn active"
          />
        ) : mode === 'active' && item.record.goal_status === 'active' ? (
          <span
            className="h-2 w-2 shrink-0 rounded-full bg-emerald-400"
            title="Active goal"
          />
        ) : null}
        <span className="truncate">{item.record.title}</span>
      </div>

      <div
        ref={menuRef}
        className="relative ml-1.5 flex shrink-0 items-center gap-0.5"
        onClick={(e) => e.stopPropagation()}
      >
        {!menuOpen && (
          <span className="text-[10px] text-slate-500 group-hover/chat:hidden">
            {relTime}
          </span>
        )}
        {mode === 'archived' ? (
          <button
            type="button"
            onClick={onRestore}
            className={`${menuOpen ? 'block' : 'hidden group-hover/chat:block'} rounded-full p-0.5 text-slate-500 hover:bg-sky-500/15 hover:text-sky-300`}
            title="Restore to active"
          >
            <ArchiveRestore className="h-3 w-3" />
          </button>
        ) : (
          <button
            type="button"
            onClick={onArchive}
            className={`${menuOpen ? 'block' : 'hidden group-hover/chat:block'} rounded-full p-0.5 text-slate-500 hover:bg-sky-500/15 hover:text-sky-300`}
            title="Archive chat"
          >
            <Archive className="h-3 w-3" />
          </button>
        )}
        <button
          type="button"
          onClick={() => setMenuOpen((v) => !v)}
          className={`${menuOpen ? 'block bg-[#262c36] text-slate-100' : 'hidden text-slate-500 group-hover/chat:block'} rounded-full p-0.5 hover:bg-[#262c36] hover:text-slate-100`}
          title="Conversation actions"
          aria-label="Conversation actions"
          aria-expanded={menuOpen}
        >
          <MoreVertical className="h-3 w-3" />
        </button>

        {menuOpen && (
          <div className="absolute right-0 top-6 z-40 w-48 overflow-hidden rounded-2xl border border-[#262c36] bg-[#131820] py-1 shadow-xl">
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
                void navigator.clipboard.writeText(item.record.title);
              }}
              className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835]"
            >
              <Copy className="h-3.5 w-3.5 text-slate-400" />
              Copy Conversation Name
            </button>
            <button
              type="button"
              onClick={() => {
                setMenuOpen(false);
                void navigator.clipboard.writeText(item.record.id);
              }}
              className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835]"
            >
              <Hash className="h-3.5 w-3.5 text-slate-400" />
              Copy Conversation ID
            </button>
            {mode === 'archived' ? (
              <button
                type="button"
                onClick={() => {
                  setMenuOpen(false);
                  onRestore();
                }}
                className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-sky-200 hover:bg-sky-500/10"
              >
                <ArchiveRestore className="h-3.5 w-3.5 text-sky-400" />
                Restore Conversation
              </button>
            ) : (
              <button
                type="button"
                onClick={() => {
                  setMenuOpen(false);
                  onArchive();
                }}
                className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835]"
              >
                <Archive className="h-3.5 w-3.5 text-sky-400" />
                Archive Conversation
              </button>
            )}
            <button
              type="button"
              onClick={() => {
                setMenuOpen(false);
                onDelete();
              }}
              className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-red-300 hover:bg-red-500/10"
            >
              <Trash2 className="h-3.5 w-3.5" />
              Delete Permanently
            </button>
          </div>
        )}
      </div>
    </div>
  );
}
