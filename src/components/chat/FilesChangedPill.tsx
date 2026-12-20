import { useMemo, useState } from 'react';
import { ChevronDown, ChevronRight, FileDiff } from 'lucide-react';
import type { ToolRunRecord } from '../../lib/types';

interface ChangedFileStat {
  path: string;
  basename: string;
  added: number;
  removed: number;
}

function safeJson(raw: string): Record<string, unknown> | null {
  try {
    const parsed: unknown = JSON.parse(raw);
    return parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null;
  } catch {
    return null;
  }
}

function lineCount(val: unknown): number {
  return typeof val === 'string' && val.length > 0 ? val.split('\n').length : 0;
}

export function FilesChangedPill({
  toolRuns,
  onReview,
}: {
  toolRuns: ToolRunRecord[];
  onReview: () => void;
}) {
  const [open, setOpen] = useState(false);

  const files = useMemo<ChangedFileStat[]>(() => {
    const byPath = new Map<string, ChangedFileStat>();
    for (const r of toolRuns) {
      if (r.status !== 'succeeded') continue;
      if (!['write_to_file', 'replace_file_content', 'multi_replace_file_content'].includes(r.tool_name)) {
        continue;
      }
      const args = safeJson(r.args_json);
      const path = typeof args?.path === 'string' ? args.path : null;
      if (!path) continue;
      let added = 0;
      let removed = 0;
      if (r.tool_name === 'write_to_file') {
        added = lineCount(args?.content);
      } else if (r.tool_name === 'replace_file_content') {
        added = lineCount(args?.replacement_content);
        removed = lineCount(args?.target_content);
      } else {
        const chunks = Array.isArray(args?.chunks) ? (args.chunks as Record<string, unknown>[]) : [];
        added = chunks.reduce((s, c) => s + lineCount(c.replacement_content), 0);
        removed = chunks.reduce((s, c) => s + lineCount(c.target_content), 0);
      }
      const prev = byPath.get(path);
      const parts = path.split(/[/\\]/);
      byPath.set(path, {
        path,
        basename: parts[parts.length - 1] || path,
        added: (prev?.added ?? 0) + added,
        removed: (prev?.removed ?? 0) + removed,
      });
    }
    return Array.from(byPath.values());
  }, [toolRuns]);

  if (files.length === 0) return null;
  const totalAdd = files.reduce((s, f) => s + f.added, 0);
  const totalRem = files.reduce((s, f) => s + f.removed, 0);

  return (
    <div className="rounded-xl border border-[#262c36] bg-[#131820] px-3.5 py-2 text-xs">
      <div className="flex items-center justify-between gap-2">
        <button
          type="button"
          onClick={() => setOpen((v) => !v)}
          className="inline-flex items-center gap-2 text-slate-200 transition hover:text-white"
        >
          <span>
            {files.length} {files.length === 1 ? 'file' : 'files'} changed
          </span>
          <span className="font-mono text-[11px]">
            <span className="text-emerald-400">+{totalAdd}</span>{' '}
            <span className="text-red-400">-{totalRem}</span>
          </span>
          {open ? <ChevronDown className="h-3.5 w-3.5 text-slate-500" /> : <ChevronRight className="h-3.5 w-3.5 text-slate-500" />}
        </button>
        <button
          type="button"
          onClick={onReview}
          className="inline-flex items-center gap-1 rounded-md border border-[#262c36] bg-[#0d1117] px-2.5 py-1 text-[11px] font-medium text-slate-200 transition hover:border-sky-400/50 hover:text-white"
        >
          <FileDiff className="h-3 w-3" />
          Review
        </button>
      </div>
      {open && (
        <div className="mt-2 space-y-1 border-t border-[#262c36] pt-2">
          {files.map((f) => (
            <div key={f.path} className="flex items-center justify-between gap-2 font-mono text-[11px]">
              <div className="flex min-w-0 items-center gap-2">
                <span className="shrink-0 text-slate-200">{f.basename}</span>
                <span className="truncate text-[10px] text-slate-500">{f.path}</span>
              </div>
              <span className="shrink-0">
                <span className="text-emerald-400">+{f.added}</span>{' '}
                <span className="text-red-400">-{f.removed}</span>
              </span>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
