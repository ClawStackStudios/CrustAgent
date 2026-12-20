import { Bot, Square, Terminal, Trash2, X } from 'lucide-react';
import type { PtySnapshot } from '../../../state/usePtyStore';
import type { TaskSnapshot } from '../../../state/useTerminalTasksStore';

export type TerminalSelection =
  | { kind: 'terminal' }
  | { kind: 'pty'; ptyId: string }
  | { kind: 'task'; taskId: string }
  | { kind: 'history' };

interface TerminalSidebarProps {
  userPtys: PtySnapshot[];
  agentTasks: TaskSnapshot[];
  selection: TerminalSelection;
  killingId: string | null;
  onSelect: (sel: TerminalSelection) => void;
  onClosePty: (ptyId: string) => void;
  onKillTask: (taskId: string) => void;
  onDismissTask: (taskId: string) => void;
}

function shellName(path: string): string {
  const parts = path.split(/[/\\]/);
  return parts[parts.length - 1] || path;
}

function shortCwd(cwd: string): string {
  if (cwd.length <= 18) return cwd;
  return `…${cwd.slice(cwd.length - 17)}`;
}

export function TerminalSidebar({
  userPtys,
  agentTasks,
  selection,
  killingId,
  onSelect,
  onClosePty,
  onKillTask,
  onDismissTask,
}: TerminalSidebarProps) {
  return (
    <aside className="flex w-48 shrink-0 flex-col gap-3 overflow-y-auto border-l border-[#262c36] bg-[#0d1117] p-2.5">
      <div>
        <div className="mb-1 flex items-center gap-1.5 px-1.5 font-mono text-[10px] font-semibold uppercase tracking-wider text-slate-500">
          <Terminal className="h-3 w-3 text-sky-400" />
          <span>User ({userPtys.length})</span>
        </div>
        {userPtys.length === 0 ? (
          <p className="px-2 py-1 text-[10px] text-slate-600">Press + to open a shell</p>
        ) : (
          <div className="space-y-0.5">
            {userPtys.map((p) => {
              const selected = selection.kind === 'pty' && selection.ptyId === p.pty_id;
              return (
                <div
                  key={p.pty_id}
                  onClick={() => onSelect({ kind: 'pty', ptyId: p.pty_id })}
                  role="button"
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') onSelect({ kind: 'pty', ptyId: p.pty_id });
                  }}
                  className={`group flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1.5 text-[11px] transition ${
                    selected
                      ? 'bg-[#1e2633] text-slate-100'
                      : 'text-slate-400 hover:bg-[#161b22] hover:text-slate-200'
                  }`}
                >
                  <span
                    className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                      p.alive ? 'bg-emerald-400' : 'bg-slate-600'
                    }`}
                  />
                  <span className="min-w-0 flex-1 truncate font-mono" title={p.cwd}>
                    {shellName(p.shell)}{' '}
                    <span className="text-[10px] text-slate-500">{shortCwd(p.cwd)}</span>
                  </span>
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      onClosePty(p.pty_id);
                    }}
                    title="Delete Terminal"
                    aria-label="Delete Terminal"
                    className="rounded p-0.5 text-slate-500 opacity-70 transition hover:bg-red-500/20 hover:text-red-300"
                  >
                    <Trash2 className="h-3 w-3" />
                  </button>
                </div>
              );
            })}
          </div>
        )}
      </div>

      <div>
        <div className="mb-1 flex items-center gap-1.5 px-1.5 font-mono text-[10px] font-semibold uppercase tracking-wider text-slate-500">
          <Bot className="h-3 w-3 text-amber-400" />
          <span>Agent ({agentTasks.length})</span>
        </div>
        {agentTasks.length === 0 ? (
          <p className="px-2 py-1 text-[10px] text-slate-600">No active agent tasks</p>
        ) : (
          <div className="space-y-0.5">
            {agentTasks.map((t) => {
              const isRunning = t.status === 'running';
              const selected = selection.kind === 'task' && selection.taskId === t.task_id;
              return (
                <div
                  key={t.task_id}
                  onClick={() => onSelect({ kind: 'task', taskId: t.task_id })}
                  role="button"
                  tabIndex={0}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter' || e.key === ' ') onSelect({ kind: 'task', taskId: t.task_id });
                  }}
                  className={`group flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1.5 text-[11px] transition ${
                    selected
                      ? 'bg-[#1e2633] text-slate-100'
                      : 'text-slate-400 hover:bg-[#161b22] hover:text-slate-200'
                  }`}
                >
                  <span
                    className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                      isRunning ? 'animate-pulse bg-amber-400' : 'bg-slate-500'
                    }`}
                  />
                  <span className="min-w-0 flex-1 truncate font-mono" title={t.command_preview}>
                    {t.command_preview}
                  </span>
                  {isRunning ? (
                    <button
                      type="button"
                      disabled={killingId === t.task_id}
                      onClick={(e) => {
                        e.stopPropagation();
                        onKillTask(t.task_id);
                      }}
                      title="Stop running task"
                      aria-label="Stop running task"
                      className="rounded p-0.5 text-red-300 opacity-80 transition hover:bg-red-500/20 hover:opacity-100 disabled:opacity-40"
                    >
                      <Square className="h-2.5 w-2.5 fill-current" />
                    </button>
                  ) : (
                    <button
                      type="button"
                      onClick={(e) => {
                        e.stopPropagation();
                        onDismissTask(t.task_id);
                      }}
                      title="Dismiss"
                      aria-label="Dismiss"
                      className="rounded p-0.5 text-slate-500 opacity-70 transition hover:bg-[#262c36] hover:text-slate-200"
                    >
                      <X className="h-3 w-3" />
                    </button>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </div>
    </aside>
  );
}
