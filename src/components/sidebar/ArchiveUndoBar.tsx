import { ArchiveRestore, X } from 'lucide-react';
import { useArchiveStore } from '../../state/useArchiveStore';

export function ArchiveUndoBar() {
  const lastArchived = useArchiveStore((s) => s.lastArchived);
  const restoreArchived = useArchiveStore((s) => s.restoreArchived);
  const clearLastArchived = useArchiveStore((s) => s.clearLastArchived);

  if (!lastArchived) return null;

  return (
    <div className="mx-2 mb-2 flex items-center justify-between gap-2 rounded-full border border-sky-500/30 bg-[#141c28] px-3 py-1.5 text-[11px] text-slate-200 shadow-sm">
      <span className="min-w-0 truncate text-slate-300">
        Archived <span className="font-medium text-slate-100">{lastArchived.title}</span>
      </span>
      <div className="flex shrink-0 items-center gap-1">
        <button
          type="button"
          onClick={() => void restoreArchived(lastArchived.id)}
          className="inline-flex items-center gap-1 rounded-full bg-sky-500/20 px-2.5 py-0.5 text-[11px] font-medium text-sky-200 transition hover:bg-sky-500/30"
        >
          <ArchiveRestore className="h-3 w-3" />
          <span>Undo</span>
        </button>
        <button
          type="button"
          onClick={clearLastArchived}
          aria-label="Dismiss"
          className="rounded-full p-0.5 text-slate-500 transition hover:bg-[#1f2838] hover:text-slate-200"
        >
          <X className="h-3 w-3" />
        </button>
      </div>
    </div>
  );
}
