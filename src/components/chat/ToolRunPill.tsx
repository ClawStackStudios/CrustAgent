import { useState } from 'react';
import { Check, Loader2, ShieldAlert, XCircle } from 'lucide-react';

interface ToolRunPillProps {
  toolName: string;
  toolSummary: string;
  status: string;
  argsJson: string;
  resultJson: string | null;
  liveOutput?: string;
  durationMs?: number | null;
}

export function ToolRunPill({
  toolName,
  toolSummary,
  status,
  argsJson,
  resultJson,
  liveOutput,
  durationMs,
}: ToolRunPillProps) {
  const [expanded, setExpanded] = useState(false);

  const icon =
    status === 'running' ? (
      <Loader2 className="h-3 w-3 animate-spin text-sky-400" />
    ) : status === 'denied' ? (
      <ShieldAlert className="h-3 w-3 text-amber-400" />
    ) : status === 'failed' || status === 'cancelled' ? (
      <XCircle className="h-3 w-3 text-red-400" />
    ) : (
      <Check className="h-3 w-3 text-emerald-400" />
    );

  return (
    <div className="inline-block max-w-full align-top">
      <button
        type="button"
        onClick={() => setExpanded((e) => !e)}
        className="inline-flex items-center gap-1.5 rounded-full border border-[#262c36] bg-[#161b22] px-2.5 py-1 text-xs text-slate-200 transition hover:border-sky-400/40"
      >
        {icon}
        <span className="font-medium">{toolSummary || toolName}</span>
        {durationMs !== null && durationMs !== undefined && (
          <span className="font-mono text-[10px] text-slate-500">{durationMs}ms</span>
        )}
      </button>

      {expanded && (
        <div className="mt-2 w-full max-w-2xl space-y-2 rounded-lg border border-[#262c36] bg-[#0d1117] p-3 text-xs">
          <div className="flex items-center justify-between text-[11px] text-slate-400">
            <span className="font-mono text-sky-300">{toolName}</span>
            <span>status: {status}</span>
          </div>
          <pre className="max-h-40 overflow-auto rounded bg-[#131820] p-2 font-mono text-[11px] text-slate-300">
            {argsJson}
          </pre>
          {(liveOutput || resultJson) && (
            <pre className="max-h-56 overflow-auto rounded bg-[#131820] p-2 font-mono text-[11px] text-slate-300">
              {resultJson ?? liveOutput}
            </pre>
          )}
        </div>
      )}
    </div>
  );
}
