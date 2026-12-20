import { Bot, History, Square, Terminal, X } from 'lucide-react';
import type { TaskSnapshot } from '../../../state/useTerminalTasksStore';

export type TerminalSelection =
  | { kind: 'task'; taskId: string }
  | { kind: 'history' };

interface TerminalSidebarProps {
  userTasks: TaskSnapshot[];
  agentTasks: TaskSnapshot[];
  historyCount: number;
  selection: TerminalSelection;
  killingId: string | null;
  onSelect: (sel: TerminalSelection) => void;
  onKill: (taskId: string) => void;
  onDismiss: (taskId: string) => void;
}

function TaskRow({
  task,
  selected,
  killing,
  onSelect,
  onKill,
  onDismiss,
}: {
  task: TaskSnapshot;
  selected: boolean;
  killing: boolean;
  onSelect: () => void;
  onKill: () => void;
  onDismiss: () => void;
}) {
  const isRunning = task.status === 'running';
  return (
    <div
      onClick={onSelect}
      role="button"
      tabIndex={0}
      onKeyDown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') onSelect();
      }}
      className={`group flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1.5 text-[11px] transition ${
        selected
          ? 'bg-[#1e2633] text-slate-100'
          : 'text-slate-400 hover:bg-[#161b22] hover:text-slate-200'
      }`}
    >
      <span
        className={`h-1.5 w-1.5 shrink-0 rounded-full ${
          isRunning
            ? 'animate-pulse bg-amber-400'
            : task.status === 'exited' && task.exit_code === 0
              ? 'bg-emerald-400'
              : 'bg-red-400'
        }`}
      />
      <span className="min-w-0 flex-1 truncate font-mono" title={task.command_preview}>
        {task.command_preview}
      </span>
      {isRunning ? (
        <button
          type="button"
          disabled={killing}
          onClick={(e) => {
            e.stopPropagation();
            onKill();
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
            onDismiss();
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
}

export function TerminalSidebar({
  userTasks,
  agentTasks,
  historyCount,
  selection,
  killingId,
  onSelect,
  onKill,
  onDismiss,
}: TerminalSidebarProps) {
  return (
    <aside className="flex w-48 shrink-0 flex-col gap-3 overflow-y-auto border-l border-[#262c36] bg-[#0d1117] p-2.5">
      <div>
        <div className="mb-1 flex items-center gap-1.5 px-1.5 font-mono text-[10px] font-semibold uppercase tracking-wider text-slate-500">
          <Terminal className="h-3 w-3 text-sky-400" />
          <span>User ({userTasks.length})</span>
        </div>
        {userTasks.length === 0 ? (
          <p className="px-2 py-1 text-[10px] text-slate-600">No active user shells</p>
        ) : (
          <div className="space-y-0.5">
            {userTasks.map((t) => (
              <TaskRow
                key={t.task_id}
                task={t}
                selected={selection.kind === 'task' && selection.taskId === t.task_id}
                killing={killingId === t.task_id}
                onSelect={() => onSelect({ kind: 'task', taskId: t.task_id })}
                onKill={() => onKill(t.task_id)}
                onDismiss={() => onDismiss(t.task_id)}
              />
            ))}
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
            {agentTasks.map((t) => (
              <TaskRow
                key={t.task_id}
                task={t}
                selected={selection.kind === 'task' && selection.taskId === t.task_id}
                killing={killingId === t.task_id}
                onSelect={() => onSelect({ kind: 'task', taskId: t.task_id })}
                onKill={() => onKill(t.task_id)}
                onDismiss={() => onDismiss(t.task_id)}
              />
            ))}
          </div>
        )}
      </div>

      <div>
        <div className="mb-1 flex items-center gap-1.5 px-1.5 font-mono text-[10px] font-semibold uppercase tracking-wider text-slate-500">
          <History className="h-3 w-3 text-slate-400" />
          <span>History</span>
        </div>
        <button
          type="button"
          onClick={() => onSelect({ kind: 'history' })}
          className={`flex w-full items-center justify-between rounded-md px-2 py-1.5 text-left text-[11px] transition ${
            selection.kind === 'history'
              ? 'bg-[#1e2633] text-slate-100'
              : 'text-slate-400 hover:bg-[#161b22] hover:text-slate-200'
          }`}
        >
          <span>Agent Audit Log</span>
          <span className="font-mono text-[10px] text-slate-500">{historyCount}</span>
        </button>
      </div>
    </aside>
  );
}
