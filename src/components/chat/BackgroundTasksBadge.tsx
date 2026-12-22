import { useMemo, useState } from 'react';
import { Terminal } from 'lucide-react';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useTerminalTasksStore } from '../../state/useTerminalTasksStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

export function BackgroundTasksBadge({ conversationId }: { conversationId: string | null }) {
  const tasksById = useTerminalTasksStore((s) => s.tasksById);
  const selectTask = useTerminalTasksStore((s) => s.selectTask);
  const setMode = useBrainPanelStore((s) => s.setMode);
  const setRightPanelOpen = useWorkbenchStore((s) => s.setRightPanelOpen);
  const [open, setOpen] = useState(false);

  const running = useMemo(
    () =>
      Object.values(tasksById).filter(
        (t) =>
          t.owner === 'agent' &&
          t.status === 'running' &&
          (!conversationId || t.conversation_id === conversationId),
      ),
    [tasksById, conversationId],
  );

  if (running.length === 0) return null;

  return (
    <div className="relative inline-block">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="inline-flex items-center gap-1.5 text-[11px] text-slate-400 transition hover:text-slate-200"
      >
        <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-amber-400" />
        <span>
          {running.length} {running.length === 1 ? 'task' : 'tasks'} running
        </span>
      </button>

      {open && (
        <div className="absolute bottom-full left-0 z-20 mb-2 w-72 rounded-xl border border-[#262c36] bg-[#131820] p-2 shadow-xl">
          <div className="mb-1.5 px-2 text-[10px] font-semibold uppercase tracking-wider text-slate-500">
            Background Tasks
          </div>
          <div className="space-y-0.5">
            {running.map((t) => (
              <button
                key={t.task_id}
                type="button"
                onClick={() => {
                  selectTask(t.task_id);
                  setMode('terminal');
                  setRightPanelOpen(true);
                  setOpen(false);
                }}
                className="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left font-mono text-[11px] text-slate-200 transition hover:bg-[#1e2633]"
              >
                <Terminal className="h-3 w-3 shrink-0 text-amber-400" />
                <span className="truncate">{t.command_preview}</span>
              </button>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
