import { useState } from 'react';
import { Check, Copy, CornerDownLeft, Terminal } from 'lucide-react';
import { StatusPill } from '../../shared/StatusPill';

export interface HistoryCommandEntry {
  toolRunId: string;
  conversationTitle?: string;
  command: string;
  cwd: string | null;
  status: string;
  durationMs: number | null;
  output: string;
  exitCode: number | null;
  timedOut: boolean;
  cancelled: boolean;
}

interface TerminalHistoryListProps {
  entries: HistoryCommandEntry[];
  onPopulateCommand: (cmd: string) => void;
}

function tone(e: HistoryCommandEntry): 'amber' | 'emerald' | 'red' | 'slate' {
  if (e.status === 'running') return 'amber';
  if (e.cancelled || e.timedOut || e.status === 'failed' || e.status === 'denied') return 'red';
  if (e.exitCode !== null && e.exitCode !== 0) return 'red';
  if (e.status === 'succeeded') return 'emerald';
  return 'slate';
}

function label(e: HistoryCommandEntry): string {
  if (e.status === 'running') return 'running';
  if (e.timedOut) return 'timed out';
  if (e.cancelled) return 'killed';
  if (e.exitCode !== null) return `exit ${e.exitCode}`;
  return e.status;
}

export function TerminalHistoryList({ entries, onPopulateCommand }: TerminalHistoryListProps) {
  const [copiedId, setCopiedId] = useState<string | null>(null);

  if (entries.length === 0) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
        <Terminal className="mb-2 h-6 w-6 text-slate-600" />
        <p>No audited agent commands yet in this conversation.</p>
      </div>
    );
  }

  return (
    <div className="min-h-0 flex-1 space-y-3 overflow-y-auto p-3.5">
      {entries.map((entry) => (
        <div key={entry.toolRunId} className="overflow-hidden rounded-lg border border-[#262c36] bg-[#0d1117]">
          <div className="flex items-center justify-between gap-2 border-b border-[#262c36] bg-[#161b22] px-3 py-2">
            <div className="flex min-w-0 items-center gap-2">
              <span className="font-mono text-[11px] font-semibold text-amber-400">$</span>
              <code className="truncate font-mono text-[11px] text-slate-100" title={entry.command}>
                {entry.command}
              </code>
              {entry.conversationTitle && (
                <span className="shrink-0 truncate rounded bg-[#1e2633] px-1.5 py-0.5 text-[9px] text-slate-400 max-w-[140px]">
                  {entry.conversationTitle}
                </span>
              )}
            </div>
            <div className="flex shrink-0 items-center gap-1.5">
              <StatusPill tone={tone(entry)}>{label(entry)}</StatusPill>
              {entry.durationMs !== null && (
                <span className="font-mono text-[10px] text-slate-500">{entry.durationMs}ms</span>
              )}
              <button
                type="button"
                onClick={() => onPopulateCommand(entry.command)}
                title="Load into command input (does not auto-run)"
                aria-label="Load into command input"
                className="rounded p-1 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
              >
                <CornerDownLeft className="h-3.5 w-3.5" />
              </button>
              <button
                type="button"
                disabled={!entry.output}
                onClick={() => {
                  void navigator.clipboard.writeText(entry.output);
                  setCopiedId(entry.toolRunId);
                  window.setTimeout(() => setCopiedId(null), 1500);
                }}
                title="Copy output"
                aria-label="Copy output"
                className="rounded p-1 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100 disabled:opacity-40"
              >
                {copiedId === entry.toolRunId ? (
                  <Check className="h-3.5 w-3.5 text-emerald-400" />
                ) : (
                  <Copy className="h-3.5 w-3.5" />
                )}
              </button>
            </div>
          </div>
          {entry.cwd && (
            <div className="border-b border-[#262c36]/60 px-3 py-1 font-mono text-[10px] text-slate-500">
              cwd: {entry.cwd}
            </div>
          )}
          <pre className="max-h-48 overflow-auto whitespace-pre-wrap break-words p-3 font-mono text-[11px] leading-relaxed text-slate-300">
            {entry.output || '(no output)'}
          </pre>
        </div>
      ))}
    </div>
  );
}
