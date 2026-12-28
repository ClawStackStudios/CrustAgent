import { useCallback, useEffect, useRef, useState } from 'react';
import {
  Check,
  ChevronDown,
  ChevronRight,
  Copy,
  FileCode2,
  Folder,
  FolderOpen,
  RefreshCw,
} from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { WorkspaceFilePreview, WorkspaceFsEntry } from '../../lib/types';
import { useFilePreviewStore } from '../../state/useFilePreviewStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

export function WorkspaceFilesView() {
  const activeWorkspaceId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const fileTarget = useFilePreviewStore((s) => s.target);
  const clearFileTarget = useFilePreviewStore((s) => s.clearTarget);
  const lineRefs = useRef<Map<number, HTMLDivElement>>(new Map());
  const [highlightLine, setHighlightLine] = useState<number | null>(null);
  const [childrenByDir, setChildrenByDir] = useState<Record<string, WorkspaceFsEntry[]>>({});
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});
  const [loadingDir, setLoadingDir] = useState<string | null>(null);
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [preview, setPreview] = useState<WorkspaceFilePreview | null>(null);
  const [loadingFile, setLoadingFile] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  const loadDir = useCallback(async (wsId: string, relPath: string) => {
    setLoadingDir(relPath);
    try {
      const entries = await ipc.listWorkspaceDir(wsId, relPath || null);
      setChildrenByDir((prev) => ({ ...prev, [relPath]: entries }));
    } catch (e) {
      setError(formatIpcError(e));
    } finally {
      setLoadingDir((curr) => (curr === relPath ? null : curr));
    }
  }, []);

  useEffect(() => {
    setChildrenByDir({});
    setExpanded({});
    setSelectedPath(null);
    setPreview(null);
    setError(null);
    if (!activeWorkspaceId) return;
    void loadDir(activeWorkspaceId, '');
  }, [activeWorkspaceId, loadDir]);

  const toggleDir = (relPath: string) => {
    if (!activeWorkspaceId) return;
    const nextOpen = !expanded[relPath];
    setExpanded((prev) => ({ ...prev, [relPath]: nextOpen }));
    if (nextOpen && !childrenByDir[relPath]) {
      void loadDir(activeWorkspaceId, relPath);
    }
  };

  const openFile = useCallback(async (relPath: string, targetLine?: number | null) => {
    if (!activeWorkspaceId) return;
    setSelectedPath(relPath);
    setHighlightLine(targetLine ?? null);
    setLoadingFile(true);
    setError(null);
    try {
      const res = await ipc.readWorkspaceFile(activeWorkspaceId, relPath);
      setPreview(res);
    } catch (e) {
      setPreview(null);
      setError(formatIpcError(e));
    } finally {
      setLoadingFile(false);
    }
  }, [activeWorkspaceId]);

  useEffect(() => {
    if (!activeWorkspaceId || !fileTarget) return;
    void openFile(fileTarget.relPath, fileTarget.line);
    clearFileTarget();
  }, [activeWorkspaceId, fileTarget, openFile, clearFileTarget]);

  useEffect(() => {
    if (!highlightLine || !preview) return;
    const node = lineRefs.current.get(highlightLine);
    node?.scrollIntoView({ block: 'center', behavior: 'smooth' });
  }, [highlightLine, preview]);

  const handleCopy = () => {
    if (!preview) return;
    void navigator.clipboard.writeText(preview.content).then(() => {
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    });
  };

  const renderTree = (parentRel: string, depth: number) => {
    const rows = childrenByDir[parentRel] ?? [];
    return rows.map((entry) => {
      const isOpen = Boolean(expanded[entry.rel_path]);
      const isSelected = selectedPath === entry.rel_path;
      const padLeft = 8 + depth * 12;
      if (entry.is_dir) {
        return (
          <div key={entry.rel_path}>
            <button
              type="button"
              onClick={() => toggleDir(entry.rel_path)}
              style={{ paddingLeft: padLeft }}
              className="flex w-full items-center gap-1.5 rounded px-2 py-1 text-left text-[12px] text-slate-300 transition hover:bg-[#1a2230] hover:text-slate-100"
            >
              {isOpen ? (
                <ChevronDown className="h-3 w-3 shrink-0 text-slate-500" />
              ) : (
                <ChevronRight className="h-3 w-3 shrink-0 text-slate-500" />
              )}
              {isOpen ? (
                <FolderOpen className="h-3.5 w-3.5 shrink-0 text-sky-400/80" />
              ) : (
                <Folder className="h-3.5 w-3.5 shrink-0 text-slate-400" />
              )}
              <span className="truncate">{entry.name}</span>
            </button>
            {isOpen && renderTree(entry.rel_path, depth + 1)}
          </div>
        );
      }
      return (
        <button
          key={entry.rel_path}
          type="button"
          onClick={() => void openFile(entry.rel_path)}
          style={{ paddingLeft: padLeft + 14 }}
          className={`flex w-full items-center gap-1.5 rounded px-2 py-1 text-left text-[12px] transition ${
            isSelected
              ? 'bg-[#1f2838] text-sky-200'
              : 'text-slate-300 hover:bg-[#1a2230] hover:text-slate-100'
          }`}
        >
          <FileCode2 className="h-3.5 w-3.5 shrink-0 text-slate-500" />
          <span className="truncate">{entry.name}</span>
        </button>
      );
    });
  };

  if (!activeWorkspaceId) {
    return (
      <div className="flex h-full items-center justify-center p-6 text-xs text-slate-500">
        Select a workspace to browse files.
      </div>
    );
  }

  return (
    <div className="flex h-full min-h-0">
      {/* Left column: 180–220px collapsible workspace file tree */}
      <div className="flex w-[196px] shrink-0 flex-col border-r border-[#1e2633] bg-[#0f141d]/60">
        <div className="flex items-center justify-between border-b border-[#1e2633] px-2.5 py-1.5">
          <span className="text-[11px] font-medium uppercase tracking-wider text-slate-500">
            Files
          </span>
          <button
            type="button"
            onClick={() => void loadDir(activeWorkspaceId, '')}
            title="Refresh workspace files"
            aria-label="Refresh workspace files"
            className="rounded p-1 text-slate-400 transition hover:bg-[#1a2230] hover:text-slate-100"
          >
            <RefreshCw className={`h-3 w-3 ${loadingDir === '' ? 'animate-spin' : ''}`} />
          </button>
        </div>
        <div className="min-h-0 flex-1 overflow-y-auto p-1.5">{renderTree('', 0)}</div>
      </div>

      {/* Right column: calm 14px/1.65 reading pane */}
      <div className="flex min-w-0 flex-1 flex-col bg-[#121721]">
        {preview && (
          <div className="flex items-center justify-between gap-2 border-b border-[#1e2633] px-3 py-1.5">
            <div className="min-w-0">
              <span className="block truncate font-mono text-[11.5px] text-slate-200">
                {preview.rel_path}
              </span>
              {preview.truncated && (
                <span className="text-[10px] text-amber-400">
                  Preview truncated at 256 KB
                </span>
              )}
            </div>
            <button
              type="button"
              onClick={handleCopy}
              title={copied ? 'Copied' : 'Copy file contents'}
              aria-label={copied ? 'Copied' : 'Copy file contents'}
              className="rounded p-1 text-slate-400 transition hover:bg-[#1f2838] hover:text-slate-100"
            >
              {copied ? (
                <Check className="h-3.5 w-3.5 text-emerald-400" />
              ) : (
                <Copy className="h-3.5 w-3.5" />
              )}
            </button>
          </div>
        )}

        <div className="min-h-0 flex-1 overflow-auto p-4">
          {loadingFile ? (
            <div className="text-xs text-slate-500">Loading file…</div>
          ) : error ? (
            <div className="rounded-lg border border-red-500/30 bg-red-500/10 p-3 text-xs text-red-200">
              {error}
            </div>
          ) : preview ? (
            <div className="font-mono text-[12.5px] leading-[1.65] text-slate-200">
              {preview.content.split('\n').map((lineText, idx) => {
                const lineNum = idx + 1;
                const isTarget = highlightLine === lineNum;
                return (
                  <div
                    key={lineNum}
                    ref={(el) => {
                      if (el) lineRefs.current.set(lineNum, el);
                      else lineRefs.current.delete(lineNum);
                    }}
                    className={`flex gap-3 rounded px-1.5 whitespace-pre-wrap break-words ${
                      isTarget ? 'bg-sky-500/18 text-sky-100 ring-1 ring-inset ring-sky-400/35' : ''
                    }`}
                  >
                    <span className="w-9 shrink-0 select-none text-right text-[11px] text-slate-600">
                      {lineNum}
                    </span>
                    <span className="min-w-0 flex-1">{lineText || '\u00A0'}</span>
                  </div>
                );
              })}
            </div>
          ) : (
            <div className="flex h-full items-center justify-center text-xs text-slate-500">
              Choose a file from the tree to preview it.
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
