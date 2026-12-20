import { useEffect, useMemo, useRef, useState } from 'react';
import { PanelRight, Plus, Terminal } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { useTerminalTasksStore } from '../../state/useTerminalTasksStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { TerminalCanvas } from './terminal/TerminalCanvas';
import {
  TerminalHistoryList,
  type HistoryCommandEntry,
} from './terminal/TerminalHistoryList';
import { TerminalSidebar, type TerminalSelection } from './terminal/TerminalSidebar';

function safeJson(raw: string | null | undefined): Record<string, unknown> | null {
  if (!raw) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    return parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null;
  } catch {
    return null;
  }
}

export function TerminalView() {
  const activeWorkspaceId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const detail = useChatStreamStore((s) => (activeConvId ? s.detailsByConv[activeConvId] : undefined));
  const liveTurn = useChatStreamStore((s) => (activeConvId ? s.liveTurnsByConv[activeConvId] : undefined));
  const terminalOutputByToolRun = useChatStreamStore((s) => s.terminalOutputByToolRun);

  const tasksById = useTerminalTasksStore((s) => s.tasksById);
  const outputByTaskId = useTerminalTasksStore((s) => s.outputByTaskId);
  const hydrateTasks = useTerminalTasksStore((s) => s.hydrateTasks);
  const removeTask = useTerminalTasksStore((s) => s.removeTask);

  const [scope, setScope] = useState<'project' | 'conversation'>('project');
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [selection, setSelection] = useState<TerminalSelection>({ kind: 'history' });
  const [killingId, setKillingId] = useState<string | null>(null);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);
  const [cmdInput, setCmdInput] = useState('');
  const [runningCmd, setRunningCmd] = useState(false);
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (!activeWorkspaceId) return;
    ipc
      .listTerminalTasks(activeWorkspaceId, scope === 'conversation' ? activeConvId : null, false)
      .then((rows) => hydrateTasks(rows))
      .catch(() => {});
  }, [activeWorkspaceId, activeConvId, scope, hydrateTasks]);

  const scopedTasks = useMemo(() => {
    return Object.values(tasksById)
      .filter((t) => {
        if (!activeWorkspaceId || t.workspace_id !== activeWorkspaceId) return false;
        if (scope === 'conversation' && activeConvId && t.conversation_id !== activeConvId) {
          return false;
        }
        return true;
      })
      .sort((a, b) => b.started_at.localeCompare(a.started_at));
  }, [tasksById, activeWorkspaceId, activeConvId, scope]);

  const userTasks = useMemo(
    () => scopedTasks.filter((t) => t.owner === 'user'),
    [scopedTasks],
  );
  const agentTasks = useMemo(
    () => scopedTasks.filter((t) => t.owner === 'agent' && t.status === 'running'),
    [scopedTasks],
  );

  // Agent-only audited command history from tool_runs (user commands are never persisted)
  const historyEntries = useMemo<HistoryCommandEntry[]>(() => {
    const byId = new Map<string, HistoryCommandEntry>();
    for (const tr of detail?.tool_runs ?? []) {
      if (tr.tool_name !== 'run_command') continue;
      const args = safeJson(tr.args_json);
      const res = safeJson(tr.result_json);
      const delta = terminalOutputByToolRun[tr.id] ?? '';
      byId.set(tr.id, {
        toolRunId: tr.id,
        command: typeof args?.command === 'string' ? args.command : '(unknown command)',
        cwd: typeof args?.cwd === 'string' ? args.cwd : null,
        status: tr.status,
        durationMs: tr.duration_ms,
        output: typeof res?.output === 'string' ? res.output : delta,
        exitCode: typeof res?.exit_code === 'number' ? res.exit_code : null,
        timedOut: res?.timed_out === true,
        cancelled: res?.cancelled === true,
      });
    }
    for (const lt of liveTurn?.tools ?? []) {
      if (lt.toolName !== 'run_command' || byId.has(lt.toolRunId)) continue;
      const args = safeJson(lt.argsPreview);
      const res = safeJson(lt.resultJson);
      byId.set(lt.toolRunId, {
        toolRunId: lt.toolRunId,
        command: typeof args?.command === 'string' ? args.command : '(unknown command)',
        cwd: typeof args?.cwd === 'string' ? args.cwd : null,
        status: lt.status,
        durationMs: lt.durationMs,
        output: typeof res?.output === 'string' ? res.output : lt.outputStream,
        exitCode: typeof res?.exit_code === 'number' ? res.exit_code : null,
        timedOut: res?.timed_out === true,
        cancelled: res?.cancelled === true,
      });
    }
    return Array.from(byId.values()).reverse();
  }, [detail?.tool_runs, liveTurn?.tools, terminalOutputByToolRun]);

  const selectedTask =
    selection.kind === 'task' ? tasksById[selection.taskId] ?? null : null;

  const handleKill = async (taskId: string) => {
    setKillingId(taskId);
    setErrorBanner(null);
    try {
      await ipc.killTerminalCommand(taskId);
    } catch (e) {
      setErrorBanner(formatIpcError(e));
    } finally {
      setKillingId(null);
    }
  };

  const handleDismiss = async (taskId: string) => {
    removeTask(taskId);
    if (selection.kind === 'task' && selection.taskId === taskId) {
      setSelection({ kind: 'history' });
    }
    try {
      await ipc.dismissTerminalTask(taskId);
    } catch {
      // already dismissed locally
    }
  };

  const handleRunUserCommand = async (e: React.FormEvent) => {
    e.preventDefault();
    const cmd = cmdInput.trim();
    if (!cmd || !activeWorkspaceId || runningCmd) return;
    const taskId =
      typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
        ? crypto.randomUUID()
        : `user-${Date.now()}-${Math.random().toString(16).slice(2)}`;
    setCmdInput('');
    setRunningCmd(true);
    setErrorBanner(null);
    setSelection({ kind: 'task', taskId });
    try {
      await ipc.runUserTerminalCommand(activeWorkspaceId, cmd, activeConvId, taskId);
    } catch (err) {
      setErrorBanner(formatIpcError(err));
    } finally {
      setRunningCmd(false);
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
      <div className="flex items-center justify-between gap-2 border-b border-[#262c36] bg-[#131820] px-3 py-1.5">
        <div className="flex items-center gap-2">
          <span className="text-xs font-semibold text-slate-100">Terminals</span>
          <select
            value={scope}
            onChange={(e) => setScope(e.target.value as 'project' | 'conversation')}
            aria-label="Terminal scope"
            className="rounded border border-[#262c36] bg-[#0d1117] px-1.5 py-0.5 text-[11px] text-slate-300 focus:border-sky-400 focus:outline-none"
          >
            <option value="project">Project</option>
            <option value="conversation">Conversation</option>
          </select>
        </div>
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => inputRef.current?.focus()}
            title="New command (focus input)"
            aria-label="New command"
            className="rounded p-1 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
          >
            <Plus className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => setSidebarOpen((v) => !v)}
            title="Toggle Terminals Sidebar"
            aria-label="Toggle Terminals Sidebar"
            className={`rounded p-1 transition hover:bg-[#212835] hover:text-slate-100 ${
              sidebarOpen ? 'bg-[#1e2633] text-sky-300' : 'text-slate-400'
            }`}
          >
            <PanelRight className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {errorBanner && (
        <div className="border-b border-red-500/30 bg-red-500/10 px-3.5 py-1.5 text-[11px] text-red-300">
          {errorBanner}
        </div>
      )}

      <div className="flex min-h-0 flex-1">
        <div className="flex min-w-0 flex-1 flex-col">
          {selection.kind === 'history' || !selectedTask ? (
            <TerminalHistoryList
              entries={historyEntries}
              onPopulateCommand={(cmd) => {
                setCmdInput(cmd);
                inputRef.current?.focus();
              }}
            />
          ) : (
            <TerminalCanvas
              task={selectedTask}
              output={outputByTaskId[selectedTask.task_id] ?? selectedTask.output_tail}
              killing={killingId === selectedTask.task_id}
              onKill={(id) => void handleKill(id)}
              onDismiss={(id) => void handleDismiss(id)}
            />
          )}

          <form
            onSubmit={(e) => void handleRunUserCommand(e)}
            className="flex items-center gap-2 border-t border-[#262c36] bg-[#0d1117] px-3 py-2"
          >
            <span className="font-mono text-xs font-semibold text-emerald-400">$</span>
            <input
              ref={inputRef}
              type="text"
              value={cmdInput}
              onChange={(e) => setCmdInput(e.target.value)}
              placeholder="Run command in workspace (always allowed, not logged)…"
              disabled={runningCmd}
              className="min-w-0 flex-1 bg-transparent font-mono text-xs text-slate-100 placeholder:text-slate-600 focus:outline-none disabled:opacity-60"
            />
            <button
              type="submit"
              disabled={!cmdInput.trim() || runningCmd}
              className="rounded border border-[#2d3543] bg-[#161b22] px-2.5 py-1 text-[11px] font-medium text-slate-200 transition hover:bg-[#212835] disabled:opacity-40"
            >
              {runningCmd ? 'Running…' : 'Run'}
            </button>
          </form>
        </div>

        {sidebarOpen && (
          <TerminalSidebar
            userTasks={userTasks}
            agentTasks={agentTasks}
            historyCount={historyEntries.length}
            selection={selection}
            killingId={killingId}
            onSelect={setSelection}
            onKill={(id) => void handleKill(id)}
            onDismiss={(id) => void handleDismiss(id)}
          />
        )}
      </div>
    </div>
  );
}
