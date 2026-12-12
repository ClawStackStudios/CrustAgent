import { useCallback, useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  AlertTriangle,
  CheckCircle2,
  ChevronDown,
  ChevronRight,
  FileDiff,
  GitBranch,
  RefreshCw,
} from 'lucide-react';
import { formatIpcError } from '../../lib/ipc';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

export interface GitDiffFile {
  path: string;
  old_path: string | null;
  status: string;
  staged: boolean;
  unstaged: boolean;
  additions: number;
  deletions: number;
  is_binary: boolean;
  diff: string;
}

export interface WorkspaceGitDiff {
  is_git_repo: boolean;
  branch: string | null;
  truncated: boolean;
  total_additions: number;
  total_deletions: number;
  files: GitDiffFile[];
}

const STATUS_BADGE: Record<string, string> = {
  M: 'border-amber-500/30 bg-amber-500/15 text-amber-300',
  A: 'border-emerald-500/30 bg-emerald-500/15 text-emerald-300',
  D: 'border-rose-500/30 bg-rose-500/15 text-rose-300',
  R: 'border-sky-500/30 bg-sky-500/15 text-sky-300',
  U: 'border-orange-500/30 bg-orange-500/15 text-orange-300',
  '?': 'border-violet-500/30 bg-violet-500/15 text-violet-300',
};

function DiffHunkLines({ diff }: { diff: string }) {
  const lines = diff.split('\n');
  return (
    <div className="overflow-x-auto border-t border-[#262c36] bg-[#0b0f14] py-1 font-mono text-[11px] leading-5">
      {lines.map((line, idx) => {
        let cls = 'text-slate-300';
        if (line.startsWith('@@ ')) {
          cls = 'bg-sky-500/10 text-sky-300';
        } else if (line.startsWith('+')) {
          cls = 'bg-emerald-500/10 text-emerald-300';
        } else if (line.startsWith('-')) {
          cls = 'bg-rose-500/10 text-rose-300';
        }
        return (
          <div key={idx} className={`whitespace-pre px-3 ${cls}`}>
            {line || ' '}
          </div>
        );
      })}
    </div>
  );
}

export function ReviewView() {
  const activeWorkspaceId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const [data, setData] = useState<WorkspaceGitDiff | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});

  const refresh = useCallback(async () => {
    if (!activeWorkspaceId) {
      setData(null);
      setError(null);
      return;
    }
    setLoading(true);
    setError(null);
    try {
      const res = await invoke<WorkspaceGitDiff>('get_workspace_git_diff', {
        workspaceId: activeWorkspaceId,
      });
      setData(res);
    } catch (e) {
      setError(formatIpcError(e));
    } finally {
      setLoading(false);
    }
  }, [activeWorkspaceId]);

  useEffect(() => {
    setCollapsed({});
    void refresh();
  }, [refresh]);

  if (!activeWorkspaceId) {
    return (
      <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
        <FileDiff className="mb-2 h-6 w-6 text-slate-600" />
        <p>Select a project to inspect its Git status and diff.</p>
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col">
      <div className="flex items-center justify-between gap-2 border-b border-[#262c36] bg-[#0b0f14] px-3.5 py-2">
        <div className="flex min-w-0 items-center gap-2">
          <span className="inline-flex items-center gap-1 rounded bg-[#1b222d] px-2 py-0.5 font-mono text-[11px] text-slate-200">
            <GitBranch className="h-3 w-3 text-emerald-400" />
            <span className="truncate">{data?.branch ?? 'Git Review'}</span>
          </span>
          {data?.is_git_repo && (
            <span className="flex items-center gap-1.5 font-mono text-[11px]">
              <span className="text-slate-400">{data.files.length} files</span>
              <span className="text-emerald-400">+{data.total_additions}</span>
              <span className="text-rose-400">-{data.total_deletions}</span>
            </span>
          )}
        </div>
        <button
          type="button"
          onClick={() => void refresh()}
          disabled={loading}
          title="Refresh Git diff"
          className="inline-flex items-center gap-1 rounded-md border border-[#262c36] bg-[#161b22] px-2 py-1 text-[11px] text-slate-300 transition hover:bg-[#212835] hover:text-slate-100 disabled:opacity-50"
        >
          <RefreshCw className={`h-3 w-3 ${loading ? 'animate-spin' : ''}`} />
          Refresh
        </button>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto p-3 space-y-2.5">
        {error && (
          <div className="rounded-lg border border-rose-500/30 bg-rose-500/10 p-3 text-xs text-rose-300">
            {error}
          </div>
        )}

        {data?.truncated && (
          <div className="flex items-center gap-2 rounded-lg border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-[11px] text-amber-200">
            <AlertTriangle className="h-3.5 w-3.5 shrink-0 text-amber-400" />
            <span>Diff output was capped at 256 KiB for safety.</span>
          </div>
        )}

        {data && !data.is_git_repo && (
          <div className="flex flex-col items-center justify-center py-12 text-center text-xs text-slate-500">
            <FileDiff className="mb-2 h-6 w-6 text-slate-600" />
            <p className="font-medium text-slate-400">Not a Git repository</p>
            <p className="mt-1 text-[11px] text-slate-600">
              Initialize Git in this workspace to inspect status and diffs.
            </p>
          </div>
        )}

        {data && data.is_git_repo && data.files.length === 0 && (
          <div className="flex flex-col items-center justify-center py-12 text-center text-xs text-slate-500">
            <CheckCircle2 className="mb-2 h-6 w-6 text-emerald-500/70" />
            <p className="font-medium text-slate-300">Working tree clean</p>
            <p className="mt-1 text-[11px] text-slate-500">No modified or untracked files.</p>
          </div>
        )}

        {data?.files.map((file) => {
          const isCollapsed = !!collapsed[file.path];
          const badgeCls = STATUS_BADGE[file.status] ?? STATUS_BADGE.M;
          return (
            <div
              key={file.path}
              className="overflow-hidden rounded-lg border border-[#262c36] bg-[#161b22]"
            >
              <button
                type="button"
                onClick={() =>
                  setCollapsed((prev) => ({ ...prev, [file.path]: !prev[file.path] }))
                }
                className="flex w-full items-center justify-between gap-2 px-3 py-2 text-left transition hover:bg-[#1c232d]"
              >
                <div className="flex min-w-0 items-center gap-2">
                  {isCollapsed ? (
                    <ChevronRight className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                  ) : (
                    <ChevronDown className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                  )}
                  <span
                    className={`inline-flex h-4 w-4 shrink-0 items-center justify-center rounded border font-mono text-[10px] font-semibold ${badgeCls}`}
                  >
                    {file.status}
                  </span>
                  <span className="truncate font-mono text-xs text-slate-200" title={file.path}>
                    {file.old_path ? `${file.old_path} → ${file.path}` : file.path}
                  </span>
                  {file.staged && (
                    <span className="shrink-0 rounded bg-emerald-500/10 px-1.5 py-0.5 text-[10px] text-emerald-300">
                      staged
                    </span>
                  )}
                </div>
                <div className="flex shrink-0 items-center gap-2 font-mono text-[11px]">
                  {file.additions > 0 && <span className="text-emerald-400">+{file.additions}</span>}
                  {file.deletions > 0 && <span className="text-rose-400">-{file.deletions}</span>}
                </div>
              </button>

              {!isCollapsed &&
                (file.diff ? (
                  <DiffHunkLines diff={file.diff} />
                ) : (
                  <div className="border-t border-[#262c36] bg-[#0b0f14] px-3 py-2 text-[11px] italic text-slate-500">
                    {file.is_binary
                      ? 'Binary file changed'
                      : file.status === '?'
                        ? 'Untracked file (no unified diff against HEAD)'
                        : 'No textual hunk changes'}
                  </div>
                ))}
            </div>
          );
        })}
      </div>
    </div>
  );
}
