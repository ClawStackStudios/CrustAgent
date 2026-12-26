import { useState } from 'react';
import { ChevronDown, ChevronRight, FileCode2, FilePlus2, Loader2, Search, Terminal } from 'lucide-react';

export interface ActivityToolItem {
  id: string;
  toolName: string;
  toolSummary: string;
  status: string;
  argsJson: string;
  resultJson: string | null;
  liveOutput?: string;
  durationMs?: number | null;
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

function basename(path: string): string {
  const parts = path.split(/[/\\]/);
  return parts[parts.length - 1] || path;
}

function countLines(text: unknown): number {
  if (typeof text !== 'string' || text.length === 0) return 0;
  return text.split('\n').length;
}

export function formatDuration(ms: number): string {
  const totalSecs = Math.max(0, Math.round(ms / 1000));
  if (totalSecs < 60) return `${totalSecs}s`;
  const mins = Math.floor(totalSecs / 60);
  const secs = totalSecs % 60;
  if (mins < 60) return secs > 0 ? `${mins}m ${secs}s` : `${mins}m`;
  const hrs = Math.floor(mins / 60);
  return `${hrs}h ${mins % 60}m`;
}

function summarizeGroup(tools: ActivityToolItem[]): string {
  const read = tools.some((t) =>
    ['view_file', 'list_dir', 'find_files', 'grep_search'].includes(t.toolName),
  );
  const cmd = tools.some((t) => t.toolName === 'run_command');
  const edit = tools.some((t) =>
    ['write_to_file', 'replace_file_content', 'multi_replace_file_content'].includes(t.toolName),
  );
  const parts: string[] = [];
  if (read) parts.push('Explored files');
  if (cmd) parts.push('ran commands');
  if (edit) parts.push('edited files');
  if (parts.length === 0) return `${tools.length} tool ${tools.length === 1 ? 'call' : 'calls'}`;
  const joined = parts.join(', ');
  return joined.charAt(0).toUpperCase() + joined.slice(1);
}

function describeRow(t: ActivityToolItem): {
  verb: string;
  target: string;
  added?: number;
  removed?: number;
  kind: 'read' | 'edit' | 'create' | 'cmd';
} {
  const args = safeJson(t.argsJson);
  const path = typeof args?.path === 'string' ? basename(args.path) : '';

  if (t.toolName === 'view_file') {
    const s = typeof args?.start_line === 'number' ? args.start_line : null;
    const e = typeof args?.end_line === 'number' ? args.end_line : null;
    const range = s && e ? ` #L${s}-${e}` : s ? ` #L${s}` : '';
    return { verb: 'Analyzed', target: `${path || t.toolSummary}${range}`, kind: 'read' };
  }
  if (t.toolName === 'write_to_file') {
    return {
      verb: 'Created',
      target: path || t.toolSummary,
      added: countLines(args?.content),
      removed: 0,
      kind: 'create',
    };
  }
  if (t.toolName === 'replace_file_content') {
    return {
      verb: 'Edited',
      target: path || t.toolSummary,
      added: countLines(args?.replacement_content),
      removed: countLines(args?.target_content),
      kind: 'edit',
    };
  }
  if (t.toolName === 'multi_replace_file_content') {
    const chunks = Array.isArray(args?.chunks) ? (args.chunks as Record<string, unknown>[]) : [];
    const added = chunks.reduce((acc, c) => acc + countLines(c.replacement_content), 0);
    const removed = chunks.reduce((acc, c) => acc + countLines(c.target_content), 0);
    return { verb: 'Edited', target: path || t.toolSummary, added, removed, kind: 'edit' };
  }
  if (t.toolName === 'run_command') {
    return { verb: 'Ran', target: t.toolSummary || String(args?.command ?? 'command'), kind: 'cmd' };
  }
  if (['list_dir', 'find_files', 'grep_search'].includes(t.toolName)) {
    return { verb: 'Searched', target: t.toolSummary || path || t.toolName, kind: 'read' };
  }
  return { verb: t.toolSummary || t.toolName, target: '', kind: 'read' };
}

export function TurnActivityAccordion({
  tools,
  isStreaming = false,
}: {
  tools: ActivityToolItem[];
  isStreaming?: boolean;
}) {
  const [open, setOpen] = useState(false);
  const [expandedRowId, setExpandedRowId] = useState<string | null>(null);
  if (tools.length === 0) return null;

  const totalMs = tools.reduce((acc, t) => acc + (t.durationMs ?? 0), 0);
  const activeTool = isStreaming ? tools.find((t) => t.status === 'running') ?? tools[tools.length - 1] : null;
  const headerLabel = activeTool
    ? `${activeTool.toolSummary || activeTool.toolName} ${totalMs > 0 ? formatDuration(totalMs) : ''}`.trim()
    : `Worked for ${totalMs > 0 ? formatDuration(totalMs) : '<1s'}`;

  return (
    <div className="space-y-0.5">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="inline-flex w-fit items-center gap-1.5 rounded px-1 py-0.5 text-xs text-slate-400 transition hover:text-slate-200 focus-visible:outline-1 focus-visible:outline-offset-[-2px] focus-visible:outline-sky-400/60"
      >
        {isStreaming && <Loader2 className="h-3 w-3 animate-spin text-sky-400" />}
        <span>{headerLabel}</span>
        {open ? <ChevronDown className="h-3 w-3 transition-transform" /> : <ChevronRight className="h-3 w-3 transition-transform" />}
      </button>

      {open && (
        <div className="ml-1 space-y-0.5 border-l border-[#262c36]/80 pl-3 pt-0.5">
          <div className="pb-0.5 text-[11px] font-medium text-slate-500">{summarizeGroup(tools)}</div>
          {tools.map((t) => {
            const d = describeRow(t);
            const rowOpen = expandedRowId === t.id;
            const Icon =
              d.kind === 'cmd'
                ? Terminal
                : d.kind === 'create'
                  ? FilePlus2
                  : d.kind === 'edit'
                    ? FileCode2
                    : Search;
            return (
              <div key={t.id}>
                <button
                  type="button"
                  onClick={() => setExpandedRowId(rowOpen ? null : t.id)}
                  className="flex w-full items-center gap-2 rounded px-1.5 py-0.5 text-left text-[11.5px] text-slate-300 transition hover:bg-[#161b22]"
                >
                  <Icon className="h-3 w-3 shrink-0 text-slate-500" />
                  <span className="text-slate-400">{d.verb}</span>
                  <span className="min-w-0 truncate font-mono text-slate-200">{d.target}</span>
                  {(d.added !== undefined || d.removed !== undefined) && (
                    <span className="shrink-0 font-mono text-[10.5px]">
                      <span className="text-emerald-400">+{d.added ?? 0}</span>{' '}
                      <span className="text-red-400">-{d.removed ?? 0}</span>
                    </span>
                  )}
                </button>
                {rowOpen && (
                  <div className="my-1 space-y-1.5 rounded-lg border border-[#262c36] bg-[#0d1117] p-2.5 text-[11px]">
                    <pre className="max-h-36 overflow-auto rounded bg-[#131820] p-2 font-mono text-slate-300">
                      {t.argsJson}
                    </pre>
                    {(t.resultJson || t.liveOutput) && (
                      <pre className="max-h-48 overflow-auto rounded bg-[#131820] p-2 font-mono text-slate-300">
                        {t.resultJson ?? t.liveOutput}
                      </pre>
                    )}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}
