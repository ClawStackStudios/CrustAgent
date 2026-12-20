import { useEffect, useMemo, useState } from 'react';
import { ipc } from '../../../lib/ipc';
import type { ToolRunRecord } from '../../../lib/types';
import type { HistoryCommandEntry } from './TerminalHistoryList';

function safeJson(raw: string | null | undefined): Record<string, unknown> | null {
  if (!raw) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    return parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null;
  } catch {
    return null;
  }
}

interface LiveToolLike {
  toolRunId: string;
  toolName: string;
  argsPreview: string;
  resultJson: string | null;
  status: string;
  durationMs: number | null;
  outputStream: string;
}

export function useTerminalHistory(
  activeWorkspaceId: string | null,
  scope: 'project' | 'conversation',
  isHistoryOpen: boolean,
  toolRuns: ToolRunRecord[] | undefined,
  liveTools: LiveToolLike[] | undefined,
  terminalOutputByToolRun: Record<string, string>,
): HistoryCommandEntry[] {
  const [projectHistory, setProjectHistory] = useState<HistoryCommandEntry[]>([]);

  useEffect(() => {
    if (!activeWorkspaceId || !isHistoryOpen || scope !== 'project') return;
    let cancelled = false;
    ipc
      .listWorkspaceTerminalHistory(activeWorkspaceId, 100)
      .then((rows) => {
        if (cancelled) return;
        setProjectHistory(
          rows.map((r) => {
            const args = safeJson(r.args_json);
            const res = safeJson(r.result_json);
            return {
              toolRunId: r.tool_run_id,
              conversationTitle: r.conversation_title,
              command: typeof args?.command === 'string' ? args.command : '(unknown command)',
              cwd: typeof args?.cwd === 'string' ? args.cwd : null,
              status: r.status,
              durationMs: r.duration_ms,
              output: typeof res?.output === 'string' ? res.output : '',
              exitCode: typeof res?.exit_code === 'number' ? res.exit_code : null,
              timedOut: res?.timed_out === true,
              cancelled: res?.cancelled === true,
            };
          }),
        );
      })
      .catch(() => {
        if (!cancelled) setProjectHistory([]);
      });
    return () => {
      cancelled = true;
    };
  }, [activeWorkspaceId, isHistoryOpen, scope, toolRuns?.length]);

  const convHistory = useMemo<HistoryCommandEntry[]>(() => {
    const byId = new Map<string, HistoryCommandEntry>();
    for (const tr of toolRuns ?? []) {
      if (tr.tool_name !== 'run_command') continue;
      const args = safeJson(tr.args_json);
      const res = safeJson(tr.result_json);
      byId.set(tr.id, {
        toolRunId: tr.id,
        command: typeof args?.command === 'string' ? args.command : '(unknown command)',
        cwd: typeof args?.cwd === 'string' ? args.cwd : null,
        status: tr.status,
        durationMs: tr.duration_ms,
        output: typeof res?.output === 'string' ? res.output : terminalOutputByToolRun[tr.id] ?? '',
        exitCode: typeof res?.exit_code === 'number' ? res.exit_code : null,
        timedOut: res?.timed_out === true,
        cancelled: res?.cancelled === true,
      });
    }
    for (const lt of liveTools ?? []) {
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
  }, [toolRuns, liveTools, terminalOutputByToolRun]);

  return scope === 'project' ? projectHistory : convHistory;
}
