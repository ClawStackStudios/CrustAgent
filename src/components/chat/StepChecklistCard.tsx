import { useState } from 'react';
import { CheckCircle2, Circle, Loader2, MinusCircle, XCircle } from 'lucide-react';
import type { StepItem } from '../../state/useStepsStore';

interface StepChecklistCardProps {
  steps: StepItem[];
  isStreaming: boolean;
}

function StepIcon({ status }: { status: StepItem['status'] }) {
  switch (status) {
    case 'done':
      return <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-slate-400" />;
    case 'in_progress':
      return <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin text-sky-400" />;
    case 'failed':
      return <XCircle className="h-3.5 w-3.5 shrink-0 text-red-400" />;
    case 'skipped':
      return <MinusCircle className="h-3.5 w-3.5 shrink-0 text-slate-500" />;
    default:
      return <Circle className="h-3.5 w-3.5 shrink-0 text-slate-600" />;
  }
}

export function StepChecklistCard({ steps, isStreaming }: StepChecklistCardProps) {
  const [expanded, setExpanded] = useState(isStreaming);
  if (steps.length === 0) return null;

  const doneCount = steps.filter(
    (s) => s.status === 'done' || s.status === 'skipped',
  ).length;
  const isOpen = isStreaming ? true : expanded;

  if (!isOpen) {
    return (
      <button
        type="button"
        onClick={() => setExpanded(true)}
        className="inline-flex items-center gap-1.5 rounded-full border border-[#262c36] bg-[#161b22] px-2.5 py-1 text-[11px] font-medium text-slate-200 transition hover:border-sky-400/40"
      >
        <CheckCircle2 className="h-3 w-3 text-emerald-400" />
        <span>
          {doneCount}/{steps.length} steps
        </span>
      </button>
    );
  }

  return (
    <div className="rounded-xl border border-[#262c36] bg-[#131820] p-3">
      <div className="space-y-1.5">
        {steps.map((step, idx) => (
          <div
            key={`${idx}-${step.title}`}
            className="flex items-center gap-2.5 text-xs"
          >
            <StepIcon status={step.status} />
            <span
              className={
                step.status === 'in_progress'
                  ? 'font-medium text-slate-100'
                  : step.status === 'done' || step.status === 'skipped'
                    ? 'text-slate-400'
                    : 'text-slate-200'
              }
            >
              {step.title}
            </span>
          </div>
        ))}
      </div>
      {!isStreaming && (
        <div className="mt-2 flex justify-end border-t border-[#262c36]/70 pt-1.5">
          <button
            type="button"
            onClick={() => setExpanded(false)}
            className="text-[10px] text-slate-500 transition hover:text-slate-200"
          >
            Collapse ({doneCount}/{steps.length} steps)
          </button>
        </div>
      )}
    </div>
  );
}
