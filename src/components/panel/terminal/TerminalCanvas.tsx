import { useEffect, useRef, useState } from 'react';
import { Check, Copy, Square, X } from 'lucide-react';
import type { TaskSnapshot } from '../../../state/useTerminalTasksStore';
import { StatusPill } from '../../shared/StatusPill';

interface TerminalCanvasProps {
  task: TaskSnapshot | null;
  output: string;
  killing: boolean;
  onKill: (taskId: string) => void;
  onDismiss: (taskId: string) => void;
}

function taskTone(task: TaskSnapshot): 'amber' | 'emerald' | 'red' | 'slate' {
  if (task.status === 'running') return 'amber';
  if (task.status === 'killed' || task.status === 'timed_out') return 'red';
  if (task.exit_code !== null && task.exit_code !== 0) return 'red';
  if (task.status === 'exited' && task.exit_code === 0) return 'emerald';
  return 'slate';
}

function taskLabel(task: TaskSnapshot): string {
  if (task.status === 'running') return task.is_daemon ? 'daemon' : 'running';
  if (task.status === 'timed_out') return 'timed out';
  if (task.status === 'killed') return 'killed';
  if (task.exit_code !== null) return `exit ${task.exit_code}`;
  return task.status;
}

export function TerminalCanvas({
  task,
  output,
  killing,
  onKill,
  onDismiss,
}: TerminalCanvasProps) {
  const [copied, setCopied] = useState(false);
  const preRef = useRef<HTMLPreElement>(null);
  const isRunning = task?.status === 'running';

  useEffect(() => {
    if (isRunning && preRef.current) {
      preRef.current.scrollTop = preRef.current.scrollHeight;
    }
  }, [isRunning, output]);

  if (!task) {
    return (
      <div className="flex flex-1 items-center justify-center p-6 text-center text-xs text-slate-500">
        Run a command below, or select an active task or Agent Audit Log from the sidebar.
      </div>
    );
  }

  return (
    <div className="flex min-h-0 flex-1 flex-col bg-[#0b0f14]">
      <div className="flex items-center justify-between gap-2 border-b border-[#262c36] bg-[#161b22] px-3 py-2">
        <div className="flex min-w-0 items-center gap-2">
          <span className="font-mono text-[11px] font-semibold text-emerald-400">$</span>
          <code className="truncate font-mono text-[11px] text-slate-100" title={task.command_preview}>
            {task.command_preview}
          </code>
        </div>
        <div className="flex shrink-0 items-center gap-1.5">
          <span
            className={`rounded px-1.5 py-0.5 text-[10px] font-medium ${
              task.owner === 'user'
                ? 'bg-sky-500/15 text-sky-300'
                : 'bg-amber-500/15 text-amber-300'
            }`}
          >
            {task.owner}
          </span>
          <StatusPill tone={taskTone(task)}>{taskLabel(task)}</StatusPill>
          <button
            type="button"
            disabled={!output}
            onClick={() => {
              void navigator.clipboard.writeText(output);
              setCopied(true);
              window.setTimeout(() => setCopied(false), 1500);
            }}
            title="Copy output"
            aria-label="Copy output"
            className="rounded p-1 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100 disabled:opacity-40"
          >
            {copied ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Copy className="h-3.5 w-3.5" />}
          </button>
          {isRunning ? (
            <button
              type="button"
              disabled={killing}
              onClick={() => onKill(task.task_id)}
              className="inline-flex items-center gap-1 rounded border border-red-500/40 bg-red-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-red-300 transition hover:bg-red-500/25 disabled:opacity-50"
            >
              <Square className="h-2.5 w-2.5 fill-current" />
              Kill
            </button>
          ) : (
            <button
              type="button"
              onClick={() => onDismiss(task.task_id)}
              title="Close card"
              aria-label="Close card"
              className="rounded p-1 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </div>

      <pre
        ref={preRef}
        className="min-h-0 flex-1 overflow-auto whitespace-pre-wrap break-words p-3 font-mono text-[11px] leading-relaxed text-slate-300"
      >
        {output || (isRunning ? 'Waiting for output…' : '(no output)')}
      </pre>
    </div>
  );
}
