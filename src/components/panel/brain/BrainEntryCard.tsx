import { useEffect, useRef } from 'react';
import { ArrowUpCircle, Trash2 } from 'lucide-react';
import type { BrainEntryRecord, BrainTier } from '../../../lib/types';
import { StatusPill } from '../../shared/StatusPill';

interface BrainEntryCardProps {
  entry: BrainEntryRecord;
  tier: BrainTier;
  busy: boolean;
  confirmingForget: boolean;
  highlighted?: boolean;
  onPromote: () => void;
  onRequestForget: () => void;
  onConfirmForget: () => void;
  onCancelForget: () => void;
}

export function BrainEntryCard({
  entry,
  tier,
  busy,
  confirmingForget,
  highlighted = false,
  onPromote,
  onRequestForget,
  onConfirmForget,
  onCancelForget,
}: BrainEntryCardProps) {
  const cardRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (highlighted) {
      cardRef.current?.scrollIntoView({ behavior: 'smooth', block: 'center' });
    }
  }, [highlighted]);

  const ringClass = highlighted
    ? 'border-sky-400/60 bg-[#121a26] ring-1 ring-sky-400/40'
    : 'border-[#262c36] bg-[#0d1117]/90';

  return (
    <div
      ref={cardRef}
      className={`group rounded-xl border p-3 transition ${ringClass}`}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="min-w-0">
          <div className="flex items-center gap-1.5">
            <StatusPill tone={entry.status === 'verified' ? 'emerald' : 'cyan'}>
              {entry.status === 'verified' ? 'Verified' : 'Open'}
            </StatusPill>
            <span className="font-mono text-[10px] text-slate-500">{entry.id}</span>
          </div>
          <h4 className="mt-1.5 text-xs font-semibold text-slate-100">{entry.summary}</h4>
        </div>

        <div className="flex shrink-0 items-center gap-1">
          {tier === 'story' && (
            <button
              type="button"
              disabled={busy}
              onClick={onPromote}
              className="rounded p-1 text-slate-400 transition hover:bg-sky-500/15 hover:text-sky-300 disabled:opacity-40"
              title="Promote to Global Promoted Memory"
            >
              <ArrowUpCircle className="h-3.5 w-3.5" />
            </button>
          )}
          {confirmingForget ? (
            <div className="flex items-center gap-1">
              <button
                type="button"
                disabled={busy}
                onClick={onConfirmForget}
                className="rounded bg-red-500/20 px-1.5 py-0.5 text-[10px] font-semibold text-red-300 hover:bg-red-500/30"
              >
                Hard Delete
              </button>
              <button
                type="button"
                onClick={onCancelForget}
                className="rounded px-1 py-0.5 text-[10px] text-slate-400 hover:text-slate-200"
              >
                Cancel
              </button>
            </div>
          ) : (
            <button
              type="button"
              disabled={busy}
              onClick={onRequestForget}
              className="rounded p-1 text-slate-500 transition hover:bg-red-500/15 hover:text-red-300 disabled:opacity-40"
              title="Hard Forget (permanent delete)"
            >
              <Trash2 className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </div>

      <p className="mt-1.5 whitespace-pre-wrap text-xs leading-relaxed text-slate-300">
        {entry.content}
      </p>
      <div className="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 font-mono text-[10px] text-slate-500">
        <span title={`Created: ${entry.created_at}`}>
          created {entry.created_at.replace('T', ' ').slice(0, 19)}Z
        </span>
        {entry.updated_at !== entry.created_at && (
          <span title={`Updated: ${entry.updated_at}`}>
            updated {entry.updated_at.replace('T', ' ').slice(0, 19)}Z
          </span>
        )}
        {entry.conversation_id && (
          <span className="rounded bg-[#161b22] px-1.5 py-0.5 text-slate-400">
            session:{entry.conversation_id.slice(0, 8)}
          </span>
        )}
        {entry.artifact_refs.map((refName) => (
          <span
            key={refName}
            className="rounded bg-sky-500/10 px-1.5 py-0.5 text-sky-300"
          >
            {refName}
          </span>
        ))}
        {entry.source_project && <span>from {entry.source_project}</span>}
      </div>
    </div>
  );
}
