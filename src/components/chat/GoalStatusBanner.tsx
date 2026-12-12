import { useEffect, useState } from 'react';
import { CheckCircle2, Compass, PauseCircle, Play, Plus, Target, X } from 'lucide-react';

export type GoalStatus = 'inactive' | 'active' | 'paused' | 'completed' | 'cancelled';
export type PlanMode = 'inactive' | 'locked' | 'awaiting_proceed';

interface GoalStatusBannerProps {
  goalStatus: GoalStatus;
  goalPrompt: string | null;
  goalContinuations: number;
  maxContinuations?: number;
  goalStartedAt: string | null;
  planMode: PlanMode;
  onResumeGoal?: () => void;
  onContinueExtra?: () => void;
  onCancelGoal?: () => void;
  onProceedPlan?: () => void;
  onCancelPlan?: () => void;
}

function formatElapsed(startedAt: string | null, nowMs: number): string {
  if (!startedAt) return '0m00s';
  const start = Date.parse(startedAt);
  if (Number.isNaN(start)) return '0m00s';
  const secs = Math.max(0, Math.floor((nowMs - start) / 1000));
  const mins = Math.floor(secs / 60);
  const rem = secs % 60;
  return `${mins}m${rem.toString().padStart(2, '0')}s`;
}

export function GoalStatusBanner({
  goalStatus,
  goalPrompt,
  goalContinuations,
  maxContinuations = 25,
  goalStartedAt,
  planMode,
  onResumeGoal,
  onContinueExtra,
  onCancelGoal,
  onProceedPlan,
  onCancelPlan,
}: GoalStatusBannerProps) {
  const showGoal = goalStatus === 'active' || goalStatus === 'paused';
  const showPlan = planMode !== 'inactive';
  const [nowMs, setNowMs] = useState(() => Date.now());

  useEffect(() => {
    if (!showGoal || goalStatus !== 'active') return;
    const id = window.setInterval(() => setNowMs(Date.now()), 1000);
    return () => window.clearInterval(id);
  }, [showGoal, goalStatus]);

  if (!showGoal && !showPlan) return null;

  const paused = goalStatus === 'paused';
  const awaitingProceed = planMode === 'awaiting_proceed';

  return (
    <div className="border-t border-slate-800/80 bg-slate-900/70 px-4 py-2">
      <div className="mx-auto flex max-w-3xl flex-col gap-1.5 text-xs">
        {showPlan && (
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-sky-500/30 bg-sky-500/10 px-3 py-1.5 text-sky-200">
            <div className="flex items-center gap-2">
              {awaitingProceed ? (
                <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-emerald-400" />
              ) : (
                <Compass className="h-3.5 w-3.5 shrink-0 text-sky-400" />
              )}
              <span>
                <strong>{awaitingProceed ? 'Plan Ready:' : '/plan Read-Only Mode:'}</strong>{' '}
                {awaitingProceed
                  ? 'Review the plan artifact and click Proceed to unlock workspace edits.'
                  : 'Exploring codebase & drafting plan artifact (writes & shell locked).'}
              </span>
            </div>
            <div className="flex items-center gap-1.5">
              {awaitingProceed && onProceedPlan && (
                <button
                  type="button"
                  onClick={onProceedPlan}
                  className="inline-flex items-center gap-1 rounded bg-emerald-400 px-2.5 py-0.5 text-[11px] font-semibold text-slate-950 hover:bg-emerald-300"
                >
                  <Play className="h-3 w-3" />
                  Proceed
                </button>
              )}
              {onCancelPlan && (
                <button
                  type="button"
                  onClick={onCancelPlan}
                  className="inline-flex items-center gap-1 rounded border border-sky-400/40 px-2 py-0.5 text-[11px] font-semibold text-sky-200 hover:bg-sky-500/20"
                >
                  <X className="h-3 w-3" />
                  Cancel
                </button>
              )}
            </div>
          </div>
        )}

        {showGoal && (
          <div
            className={`flex flex-wrap items-center justify-between gap-2 rounded-md border px-3 py-1.5 ${
              paused
                ? 'border-amber-500/30 bg-amber-500/10 text-amber-200'
                : 'border-violet-500/30 bg-violet-500/10 text-violet-200'
            }`}
          >
            <div className="flex min-w-0 items-center gap-2">
              {paused ? (
                <PauseCircle className="h-3.5 w-3.5 shrink-0 text-amber-400" />
              ) : (
                <Target className="h-3.5 w-3.5 shrink-0 text-violet-400" />
              )}
              <span className="truncate">
                <strong>{paused ? 'Goal Paused:' : 'Active Goal:'}</strong>{' '}
                {goalPrompt ?? 'Autonomous loop'}
              </span>
              <span className="shrink-0 rounded bg-slate-950/50 px-1.5 py-0.5 font-mono text-[10px]">
                {goalContinuations}/{maxContinuations} · {formatElapsed(goalStartedAt, nowMs)}
              </span>
            </div>
            <div className="flex items-center gap-1.5">
              {paused && onResumeGoal && (
                <button
                  type="button"
                  onClick={onResumeGoal}
                  className="inline-flex items-center gap-1 rounded bg-amber-400 px-2.5 py-0.5 text-[11px] font-semibold text-slate-950 hover:bg-amber-300"
                >
                  <Play className="h-3 w-3" />
                  Resume
                </button>
              )}
              {paused && onContinueExtra && (
                <button
                  type="button"
                  onClick={onContinueExtra}
                  className="inline-flex items-center gap-1 rounded border border-amber-400/40 bg-amber-500/15 px-2 py-0.5 text-[11px] font-semibold text-amber-200 hover:bg-amber-500/25"
                >
                  <Plus className="h-3 w-3" />
                  Continue +25
                </button>
              )}
              {onCancelGoal && (
                <button
                  type="button"
                  onClick={onCancelGoal}
                  className="inline-flex items-center gap-1 rounded border border-slate-600/60 px-2 py-0.5 text-[11px] font-semibold text-slate-200 hover:bg-slate-800"
                >
                  <X className="h-3 w-3" />
                  Cancel
                </button>
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
