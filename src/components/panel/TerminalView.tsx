import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { History, PanelRight, Plus, Terminal } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { usePtyStore } from '../../state/usePtyStore';
import { useTerminalTasksStore } from '../../state/useTerminalTasksStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { TerminalCanvas } from './terminal/TerminalCanvas';
import { TerminalHistoryList } from './terminal/TerminalHistoryList';
import { TerminalPtyView } from './terminal/TerminalPtyView';
import { TerminalSidebar, type TerminalSelection } from './terminal/TerminalSidebar';
import { useTerminalHistory } from './terminal/useTerminalHistory';

export function TerminalView() {
  const activeWorkspaceId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const detail = useChatStreamStore((s) => (activeConvId ? s.detailsByConv[activeConvId] : undefined));
  const liveTurn = useChatStreamStore((s) => (activeConvId ? s.liveTurnsByConv[activeConvId] : undefined));
  const terminalOutputByToolRun = useChatStreamStore((s) => s.terminalOutputByToolRun);

  const ptysById = usePtyStore((s) => s.ptysById);
  const upsertPty = usePtyStore((s) => s.upsertPty);
  const removePty = usePtyStore((s) => s.removePty);
  const hydratePtys = usePtyStore((s) => s.hydratePtys);

  const tasksById = useTerminalTasksStore((s) => s.tasksById);
  const outputByTaskId = useTerminalTasksStore((s) => s.outputByTaskId);
  const selectedTaskId = useTerminalTasksStore((s) => s.selectedTaskId);
  const selectTask = useTerminalTasksStore((s) => s.selectTask);
  const hydrateTasks = useTerminalTasksStore((s) => s.hydrateTasks);
  const removeTask = useTerminalTasksStore((s) => s.removeTask);

  const [scope, setScope] = useState<'project' | 'conversation'>('project');
  const [sidebarOpen, setSidebarOpen] = useState(true);
  const [selection, setSelection] = useState<TerminalSelection>({ kind: 'terminal' });
  const [killingId, setKillingId] = useState<string | null>(null);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);
  const autoSpawnedWsRef = useRef<Set<string>>(new Set());

  const spawnPty = useCallback(async () => {
    if (!activeWorkspaceId) return null;
    setErrorBanner(null);
    try {
      const snap = await ipc.ptySpawn(activeWorkspaceId, 80, 24, activeConvId);
      upsertPty(snap);
      setSelection({ kind: 'pty', ptyId: snap.pty_id });
      return snap;
    } catch (err) {
      setErrorBanner(formatIpcError(err));
      return null;
    }
  }, [activeWorkspaceId, activeConvId, upsertPty]);

  useEffect(() => {
    if (!selectedTaskId) return;
    setSelection({ kind: 'task', taskId: selectedTaskId });
    selectTask(null);
  }, [selectedTaskId, selectTask]);

  useEffect(() => {
    if (!activeWorkspaceId) return;
    ipc
      .listTerminalTasks(activeWorkspaceId, scope === 'conversation' ? activeConvId : null, false)
      .then((rows) => hydrateTasks(rows))
      .catch(() => {});
    ipc
      .ptyList(activeWorkspaceId)
      .then((rows) => {
        hydratePtys(rows);
        if (rows.length > 0) {
          setSelection((prev) =>
            prev.kind === 'terminal' ? { kind: 'pty', ptyId: rows[0].pty_id } : prev,
          );
          return;
        }
        // Do not auto-spawn an interactive PTY when opening directly to inspect an agent task
        if (useTerminalTasksStore.getState().selectedTaskId) return;
        setSelection((prev) => {
          if (prev.kind === 'terminal' && !autoSpawnedWsRef.current.has(activeWorkspaceId)) {
            autoSpawnedWsRef.current.add(activeWorkspaceId);
            void spawnPty();
          }
          return prev;
        });
      })
      .catch(() => {});
  }, [activeWorkspaceId, activeConvId, scope, hydrateTasks, hydratePtys, spawnPty]);

  const activeHistory = useTerminalHistory(
    activeWorkspaceId,
    scope,
    selection.kind === 'history',
    detail?.tool_runs,
    liveTurn?.tools,
    terminalOutputByToolRun,
  );

  const userPtys = useMemo(
    () =>
      Object.values(ptysById)
        .filter((p) => {
          if (!activeWorkspaceId || p.workspace_id !== activeWorkspaceId) return false;
          if (scope === 'conversation' && activeConvId && p.conversation_id !== activeConvId) {
            return false;
          }
          return true;
        })
        .sort((a, b) => b.started_at.localeCompare(a.started_at)),
    [ptysById, activeWorkspaceId, activeConvId, scope],
  );

  const agentTasks = useMemo(
    () =>
      Object.values(tasksById)
        .filter((t) => {
          if (!activeWorkspaceId || t.workspace_id !== activeWorkspaceId) return false;
          if (scope === 'conversation' && activeConvId && t.conversation_id !== activeConvId) {
            return false;
          }
          return t.owner === 'agent' && t.status === 'running';
        })
        .sort((a, b) => b.started_at.localeCompare(a.started_at)),
    [tasksById, activeWorkspaceId, activeConvId, scope],
  );

  const selectedPty =
    selection.kind === 'pty'
      ? ptysById[selection.ptyId] ?? null
      : selection.kind === 'terminal'
        ? userPtys[0] ?? null
        : null;
  const selectedTask =
    selection.kind === 'task' ? tasksById[selection.taskId] ?? null : null;

  const handleClosePty = async (ptyId: string) => {
    removePty(ptyId);
    if (selection.kind === 'pty' && selection.ptyId === ptyId) {
      setSelection({ kind: 'terminal' });
    }
    try {
      await ipc.ptyClose(ptyId);
    } catch (e) {
      setErrorBanner(formatIpcError(e));
    }
  };

  const handleKillTask = async (taskId: string) => {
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

  const handleDismissTask = async (taskId: string) => {
    removeTask(taskId);
    if (selection.kind === 'task' && selection.taskId === taskId) {
      setSelection({ kind: 'terminal' });
    }
    try {
      await ipc.dismissTerminalTask(taskId);
    } catch {
      // already dismissed locally
    }
  };

  const handlePopulateFromHistory = async (cmd: string) => {
    const target = selectedPty?.alive ? selectedPty : userPtys.find((p) => p.alive) ?? (await spawnPty());
    if (!target) return;
    setSelection({ kind: 'pty', ptyId: target.pty_id });
    // Populate without trailing newline so user reviews before pressing Enter
    await ipc.ptyWrite(target.pty_id, cmd);
  };

  if (!activeWorkspaceId) {
    return (
      <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
        <Terminal className="mb-2 h-6 w-6 text-slate-600" />
        <p>Select a workspace to open an interactive terminal.</p>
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
            onClick={() =>
              setSelection((prev) =>
                prev.kind === 'history' ? { kind: 'terminal' } : { kind: 'history' },
              )
            }
            title={`Toggle Agent Command History (${scope === 'project' ? 'Project' : 'Conversation'})`}
            aria-label="Toggle command history"
            className={`rounded p-1 transition hover:bg-[#212835] hover:text-slate-100 ${
              selection.kind === 'history' ? 'bg-[#1e2633] text-amber-300' : 'text-slate-400'
            }`}
          >
            <History className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => void spawnPty()}
            title="Add Terminal"
            aria-label="Add Terminal"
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
          {selection.kind === 'history' ? (
            <TerminalHistoryList
              entries={activeHistory}
              onPopulateCommand={(cmd) => void handlePopulateFromHistory(cmd)}
            />
          ) : selectedTask ? (
            <TerminalCanvas
              task={selectedTask}
              output={outputByTaskId[selectedTask.task_id] ?? selectedTask.output_tail}
              killing={killingId === selectedTask.task_id}
              onKill={(id) => void handleKillTask(id)}
              onDismiss={(id) => void handleDismissTask(id)}
            />
          ) : selectedPty ? (
            <TerminalPtyView pty={selectedPty} />
          ) : (
            <div className="flex flex-1 flex-col items-center justify-center gap-2 p-6 text-center text-xs text-slate-500">
              <Terminal className="h-6 w-6 text-slate-600" />
              <p>No active shell in this view. Click + to open a terminal.</p>
            </div>
          )}
        </div>

        {sidebarOpen && (
          <TerminalSidebar
            userPtys={userPtys}
            agentTasks={agentTasks}
            selection={selection}
            killingId={killingId}
            onSelect={setSelection}
            onClosePty={(id) => void handleClosePty(id)}
            onKillTask={(id) => void handleKillTask(id)}
            onDismissTask={(id) => void handleDismissTask(id)}
          />
        )}
      </div>
    </div>
  );
}
