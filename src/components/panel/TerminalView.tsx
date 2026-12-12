import { useEffect, useMemo, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { Check, Copy, Square, Terminal } from 'lucide-react';
import { formatIpcError } from '../../lib/ipc';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { StatusPill } from '../shared/StatusPill';

interface TerminalEntry {
  toolRunId: string;
  command: string;
  cwd: string | null;
  status: string;
  durationMs: number | null;
  output: string;
  exitCode: number | null;
  timedOut: boolean;
  cancelled: boolean;
  commandId: string | null;
}

function safeJson(raw: string | null | undefined): Record<string, unknown> | null {
  if (!raw) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    return parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null;
  } catch {
    return null;
  }
}

function buildEntry(
  toolRunId: string,
  status: string,
  durationMs: number | null,
  argsRaw: string,
  resultRaw: string | null,
  liveDelta: string,
): TerminalEntry {
  const args = safeJson(argsRaw);
  const res = safeJson(resultRaw);
  const command = typeof args?.command === 'string' ? args.command : '(unknown command)';
  const cwd = typeof args?.cwd === 'string' ? args.cwd : null;
  const resultOutput = typeof res?.output === 'string' ? res.output : null;
  const exitCode = typeof res?.exit_code === 'number' ? res.exit_code : null;
  const timedOut = res?.timed_out === true;
  const cancelled = res?.cancelled === true;
  const commandId = typeof res?.command_id === 'string' ? res.command_id : null;

  return {
    toolRunId,
    command,
    cwd,
    status,
    durationMs,
    output: resultOutput ?? liveDelta,
    exitCode,
    timedOut,
    cancelled,
    commandId,
  };
}

function statusTone(entry: TerminalEntry): 'amber' | 'emerald' | 'red' | 'slate' {
  if (entry.status === 'running') return 'amber';
  if (entry.cancelled || entry.timedOut || entry.status === 'failed' || entry.status === 'denied') return 'red';
  if (entry.exitCode === 0 || entry.status === 'succeeded') return 'emerald';
  if (entry.exitCode !== null && entry.exitCode !== 0) return 'red';
  return 'slate';
}

function statusLabel(entry: TerminalEntry): string {
  if (entry.status === 'running') return 'running';
  if (entry.timedOut) return 'timed out';
  if (entry.cancelled) return 'killed';
  if (entry.exitCode !== null) return `exit ${entry.exitCode}`;
  return entry.status;
}

function TerminalCard({
  entry,
  killing,
  onKill,
}: {
  entry: TerminalEntry;
  killing: boolean;
  onKill: (commandId: string) => void;
}) {
  const [copied, setCopied] = useState(false);
  const preRef = useRef<HTMLPreElement>(null);
  const isRunning = entry.status === 'running';

  useEffect(() => {
    if (isRunning && preRef.current) {
      preRef.current.scrollTop = preRef.current.scrollHeight;
    }
  }, [isRunning, entry.output]);

  return (
    <div className="overflow-hidden rounded-lg border border-[#262c36] bg-[#0d1117]">
      <div className="flex items-center justify-between gap-2 border-b border-[#262c36] bg-[#161b22] px-3 py-2">
        <div className="flex min-w-0 items-center gap-2">
          <span className="font-mono text-[11px] font-semibold text-emerald-400">$</span>
          <code className="truncate font-mono text-[11px] text-slate-100" title={entry.command}>
            {entry.command}
          </code>
        </div>
        <div className="flex shrink-0 items-center gap-1.5">
          <StatusPill tone={statusTone(entry)}>{statusLabel(entry)}</StatusPill>
          {entry.durationMs !== null && (
            <span className="font-mono text-[10px] text-slate-500">{entry.durationMs}ms</span>
          )}
          <button
            type="button"
            disabled={!entry.output}
            onClick={() => {
              void navigator.clipboard.writeText(entry.output);
              setCopied(true);
              window.setTimeout(() => setCopied(false), 1500);
            }}
            title="Copy output"
            aria-label="Copy output"
            className="rounded p-1 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100 disabled:opacity-40"
          >
            {copied ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Copy className="h-3.5 w-3.5" />}
          </button>
          {isRunning && (
            <button
              type="button"
              disabled={killing}
              onClick={() => onKill(entry.commandId ?? entry.toolRunId)}
              title="Kill running command"
              aria-label="Kill running command"
              className="inline-flex items-center gap-1 rounded border border-red-500/40 bg-red-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-red-300 transition hover:bg-red-500/25 disabled:opacity-50"
            >
              <Square className="h-2.5 w-2.5 fill-current" />
              Kill
            </button>
          )}
        </div>
      </div>

      {entry.cwd && (
        <div className="border-b border-[#262c36]/60 px-3 py-1 font-mono text-[10px] text-slate-500">
          cwd: {entry.cwd}
        </div>
      )}

      <pre
        ref={preRef}
        className="max-h-64 overflow-auto whitespace-pre-wrap break-words p-3 font-mono text-[11px] leading-relaxed text-slate-300"
      >
        {entry.output || (isRunning ? 'Waiting for output…' : '(no output)')}
      </pre>
    </div>
  );
}

export function TerminalView() {
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const detail = useChatStreamStore((s) => (activeConvId ? s.detailsByConv[activeConvId] : undefined));
  const liveTurn = useChatStreamStore((s) => (activeConvId ? s.liveTurnsByConv[activeConvId] : undefined));
  const terminalOutputByToolRun = useChatStreamStore((s) => s.terminalOutputByToolRun);
  const [killingId, setKillingId] = useState<string | null>(null);
  const [killError, setKillError] = useState<string | null>(null);

  const entries = useMemo(() => {
    const byId = new Map<string, TerminalEntry>();
    for (const tr of detail?.tool_runs ?? []) {
      if (tr.tool_name !== 'run_command') continue;
      const delta = terminalOutputByToolRun[tr.id] ?? '';
      byId.set(tr.id, buildEntry(tr.id, tr.status, tr.duration_ms, tr.args_json, tr.result_json, delta));
    }
    for (const lt of liveTurn?.tools ?? []) {
      if (lt.toolName !== 'run_command') continue;
      const delta = terminalOutputByToolRun[lt.toolRunId] ?? lt.outputStream;
      byId.set(
        lt.toolRunId,
        buildEntry(lt.toolRunId, lt.status, lt.durationMs, lt.argsPreview, lt.resultJson, delta),
      );
    }
    return Array.from(byId.values()).reverse();
  }, [detail?.tool_runs, liveTurn?.tools, terminalOutputByToolRun]);

  const handleKill = async (commandId: string) => {
    setKillingId(commandId);
    setKillError(null);
    try {
      await invoke('kill_terminal_command', { commandId });
    } catch (e) {
      setKillError(formatIpcError(e));
    } finally {
      setKillingId(null);
    }
  };

  if (!activeConvId) {
    return (
      <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
        <Terminal className="mb-2 h-6 w-6 text-slate-600" />
        <p>Select a conversation to view run_command streams &amp; history.</p>
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col">
      {killError && (
        <div className="border-b border-red-500/30 bg-red-500/10 px-3.5 py-2 text-[11px] text-red-300">
          {killError}
        </div>
      )}
      <div className="min-h-0 flex-1 space-y-3 overflow-y-auto p-3.5">
        {entries.length === 0 ? (
          <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
            <Terminal className="mb-2 h-6 w-6 text-slate-600" />
            <p>No terminal commands have run in this session yet.</p>
          </div>
        ) : (
          entries.map((entry) => (
            <TerminalCard
              key={entry.toolRunId}
              entry={entry}
              killing={killingId === (entry.commandId ?? entry.toolRunId)}
              onKill={handleKill}
            />
          ))
        )}
      </div>
    </div>
  );
}
