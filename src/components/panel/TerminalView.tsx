import { useEffect, useMemo, useRef, useState } from 'react';
import { Check, Copy, Square, Terminal } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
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
  source?: 'user' | 'agent';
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
    source: 'agent',
  };
}

function statusTone(entry: TerminalEntry): 'amber' | 'emerald' | 'red' | 'slate' {
  if (entry.status === 'running') return 'amber';
  if (entry.cancelled || entry.timedOut || entry.status === 'failed' || entry.status === 'denied') return 'red';
  if (entry.exitCode !== null && entry.exitCode !== 0) return 'red';
  if (entry.status === 'succeeded') return 'emerald';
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
          {entry.source === 'user' && (
            <span className="rounded bg-sky-500/15 px-1.5 py-0.5 text-[10px] font-medium text-sky-300">
              you
            </span>
          )}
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
  const activeWorkspaceId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const detail = useChatStreamStore((s) => (activeConvId ? s.detailsByConv[activeConvId] : undefined));
  const liveTurn = useChatStreamStore((s) => (activeConvId ? s.liveTurnsByConv[activeConvId] : undefined));
  const terminalOutputByToolRun = useChatStreamStore((s) => s.terminalOutputByToolRun);
  const [killingId, setKillingId] = useState<string | null>(null);
  const [killError, setKillError] = useState<string | null>(null);
  const [userEntries, setUserEntries] = useState<TerminalEntry[]>([]);
  const [cmdInput, setCmdInput] = useState('');
  const [runningUserCmd, setRunningUserCmd] = useState(false);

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
    return [...userEntries, ...Array.from(byId.values()).reverse()];
  }, [detail?.tool_runs, liveTurn?.tools, terminalOutputByToolRun, userEntries]);

  const handleKill = async (commandId: string) => {
    setKillingId(commandId);
    setKillError(null);
    try {
      await ipc.killTerminalCommand(commandId);
    } catch (e) {
      setKillError(formatIpcError(e));
    } finally {
      setKillingId(null);
    }
  };

  const handleRunUserCommand = async (e: React.FormEvent) => {
    e.preventDefault();
    const cmd = cmdInput.trim();
    if (!cmd || !activeWorkspaceId || runningUserCmd) return;
    const localId = `user-${Date.now()}`;
    setCmdInput('');
    setRunningUserCmd(true);
    setKillError(null);
    setUserEntries((prev) => [
      {
        toolRunId: localId,
        command: cmd,
        cwd: null,
        status: 'running',
        durationMs: null,
        output: '',
        exitCode: null,
        timedOut: false,
        cancelled: false,
        commandId: null,
        source: 'user',
      },
      ...prev,
    ]);
    try {
      const res = await ipc.runUserTerminalCommand(activeWorkspaceId, cmd);
      setUserEntries((prev) =>
        prev.map((item) =>
          item.toolRunId === localId
            ? {
                ...item,
                status: res.cancelled ? 'cancelled' : res.exit_code === 0 ? 'succeeded' : 'failed',
                durationMs: res.duration_ms,
                output: res.output,
                exitCode: res.exit_code,
                timedOut: res.timed_out,
                cancelled: res.cancelled,
                commandId: res.command_id,
              }
            : item,
        ),
      );
    } catch (err) {
      setUserEntries((prev) =>
        prev.map((item) =>
          item.toolRunId === localId
            ? { ...item, status: 'failed', output: formatIpcError(err) }
            : item,
        ),
      );
    } finally {
      setRunningUserCmd(false);
    }
  };

  if (!activeWorkspaceId) {
    return (
      <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
        <Terminal className="mb-2 h-6 w-6 text-slate-600" />
        <p>Select a workspace to run commands or view terminal streams.</p>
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
            <p>No terminal commands have run yet. Run a command below, or approve agent commands in Chat.</p>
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

      <form
        onSubmit={(e) => void handleRunUserCommand(e)}
        className="flex items-center gap-2 border-t border-[#262c36] bg-[#0d1117] px-3 py-2"
      >
        <span className="font-mono text-xs font-semibold text-emerald-400">$</span>
        <input
          type="text"
          value={cmdInput}
          onChange={(e) => setCmdInput(e.target.value)}
          placeholder="Run command in workspace (always allowed)…"
          disabled={runningUserCmd}
          className="min-w-0 flex-1 bg-transparent font-mono text-xs text-slate-100 placeholder:text-slate-600 focus:outline-none disabled:opacity-60"
        />
        <button
          type="submit"
          disabled={!cmdInput.trim() || runningUserCmd}
          className="rounded border border-[#2d3543] bg-[#161b22] px-2.5 py-1 text-[11px] font-medium text-slate-200 transition hover:bg-[#212835] disabled:opacity-40"
        >
          {runningUserCmd ? 'Running…' : 'Run'}
        </button>
      </form>
    </div>
  );
}
