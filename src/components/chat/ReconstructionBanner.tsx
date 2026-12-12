import { CheckCircle2, Lock, Unlock } from 'lucide-react';
import type { SessionMode } from '../../lib/types';

interface ReconstructionBannerProps {
  sessionMode: SessionMode;
  sessionIntent: string | null;
  onRelease: () => void;
}

export function ReconstructionBanner({
  sessionMode,
  sessionIntent,
  onRelease,
}: ReconstructionBannerProps) {
  if (sessionMode === 'normal') return null;

  const awaiting = sessionMode === 'reconstruction_awaiting_confirm';

  return (
    <div
      className={`border-t px-4 py-2 ${
        awaiting
          ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-200'
          : 'border-amber-500/30 bg-amber-500/10 text-amber-200'
      }`}
    >
      <div className="mx-auto flex max-w-3xl flex-wrap items-center justify-between gap-2 text-xs">
        <div className="flex items-center gap-2">
          {awaiting ? (
            <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-emerald-400" />
          ) : (
            <Lock className="h-3.5 w-3.5 shrink-0 text-amber-400" />
          )}
          <span>
            <strong>
              {awaiting
                ? 'Reconstruction Ready — Confirm Trajectory:'
                : '/session-open Reconstruction Lock Active:'}
            </strong>{' '}
            {awaiting
              ? 'Reply in chat or click Confirm & Unlock to resume workspace tools.'
              : `Walking Story → Artifacts → Transcript tail (${sessionIntent ?? 're-aligning'}). Workspace writes & shell are locked.`}
          </span>
        </div>

        <button
          type="button"
          onClick={onRelease}
          className={`inline-flex items-center gap-1 rounded-md px-2.5 py-1 text-[11px] font-semibold transition ${
            awaiting
              ? 'bg-emerald-400 text-slate-950 hover:bg-emerald-300'
              : 'border border-amber-400/40 bg-amber-500/15 text-amber-200 hover:bg-amber-500/25'
          }`}
        >
          <Unlock className="h-3 w-3" />
          {awaiting ? 'Confirm & Unlock' : 'Cancel Lock'}
        </button>
      </div>
    </div>
  );
}
