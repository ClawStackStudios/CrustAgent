import { Archive, ArchiveRestore, Trash2 } from 'lucide-react';
import type { ConversationSummary } from '../../lib/types';

interface ProjectTreeChatRowProps {
  item: ConversationSummary;
  mode?: 'active' | 'archived';
  active: boolean;
  isStreaming: boolean;
  gateCount: number;
  relTime: string;
  onSelect: () => void;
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
  onArchive,
  onRestore,
  onDelete,
}: ProjectTreeChatRowProps) {
  return (
    <div
      onClick={onSelect}
      className={`group/chat flex cursor-pointer items-center justify-between rounded-md px-2 py-1.5 text-xs transition ${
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

      <div className="ml-1.5 flex shrink-0 items-center gap-0.5">
        <span className="text-[10px] text-slate-500 group-hover/chat:hidden">
          {relTime}
        </span>
        {mode === 'archived' ? (
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onRestore();
            }}
            className="hidden rounded-full p-0.5 text-slate-500 hover:bg-sky-500/15 hover:text-sky-300 group-hover/chat:block"
            title="Restore to active"
          >
            <ArchiveRestore className="h-3 w-3" />
          </button>
        ) : (
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              onArchive();
            }}
            className="hidden rounded-full p-0.5 text-slate-500 hover:bg-sky-500/15 hover:text-sky-300 group-hover/chat:block"
            title="Archive chat"
          >
            <Archive className="h-3 w-3" />
          </button>
        )}
        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            onDelete();
          }}
          className="hidden rounded-full p-0.5 text-slate-500 hover:bg-red-500/15 hover:text-red-300 group-hover/chat:block"
          title="Delete permanently"
        >
          <Trash2 className="h-3 w-3" />
        </button>
      </div>
    </div>
  );
}
