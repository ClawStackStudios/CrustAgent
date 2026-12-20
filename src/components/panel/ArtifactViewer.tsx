import { useEffect, useRef, useState } from 'react';
import { Check, Copy, FileText, History, Info, MessageSquarePlus, MoreVertical } from 'lucide-react';
import {
  EMPTY_ARTIFACT_COMMENTS,
  useArtifactCommentsStore,
} from '../../state/useArtifactCommentsStore';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { MarkdownView } from '../shared/MarkdownView';
import { ArtifactLineReview } from './ArtifactLineReview';

function formatUtc(iso: string | undefined): string | null {
  return iso ? `${iso.replace('T', ' ').slice(0, 19)}Z` : null;
}

export function ArtifactViewer() {
  const activeWsId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const {
    artifacts,
    workspaceArtifacts,
    selectedArtifactId,
    artifactContent,
    selectArtifact,
    loadWorkspaceArtifacts,
  } = useBrainPanelStore();
  const pendingComments =
    useArtifactCommentsStore((s) => (activeConvId ? s.commentsByConv[activeConvId] : undefined)) ??
    EMPTY_ARTIFACT_COMMENTS;

  const [scope, setScope] = useState<'session' | 'workspace'>('session');
  const [reviewMode, setReviewMode] = useState(false);
  const [menuOpen, setMenuOpen] = useState(false);
  const [showMeta, setShowMeta] = useState(false);
  const [copied, setCopied] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (scope === 'workspace' && activeWsId) void loadWorkspaceArtifacts(activeWsId);
  }, [scope, activeWsId, loadWorkspaceArtifacts]);

  useEffect(() => {
    if (!menuOpen) return;
    const onDown = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) setMenuOpen(false);
    };
    window.addEventListener('mousedown', onDown);
    return () => window.removeEventListener('mousedown', onDown);
  }, [menuOpen]);

  const active = artifacts.find((a) => a.id === selectedArtifactId) ?? artifacts[0];
  const activeWsItem =
    workspaceArtifacts.find((a) => a.artifact_id === selectedArtifactId) ?? workspaceArtifacts[0];
  const activeId = scope === 'session' ? active?.id : activeWsItem?.artifact_id;
  const activeFilename =
    (scope === 'session' ? active?.filename : activeWsItem?.filename) ?? 'artifact.md';
  const commentCountForActive = pendingComments.filter((c) => c.artifactId === activeId).length;
  const title = scope === 'session'
    ? active?.title || active?.filename || 'Artifacts'
    : activeWsItem?.title || activeWsItem?.filename || 'Workspace History';
  const utcTime = formatUtc(scope === 'session' ? active?.updated_at : activeWsItem?.updated_at);

  if (!activeConvId && workspaceArtifacts.length === 0) {
    return (
      <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
        <FileText className="mb-2 h-6 w-6 text-slate-600" />
        <p>No artifacts in this conversation yet.</p>
        <p className="mt-1 text-[11px] text-slate-600">
          When CrustAgent calls <code className="font-mono">write_artifact</code>, Markdown and
          Mermaid diagrams render here live.
        </p>
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col">
      {/* Sub-header: title + UTC updated_at + Line Review + ⋮ actions */}
      <div className="flex items-center justify-between gap-2 border-b border-[#262c36] bg-[#0b0f14] px-3.5 py-2">
        <div className="flex min-w-0 items-center gap-2">
          <h2 className="truncate text-xs font-semibold text-slate-100" title={title}>
            {title}
          </h2>
          {scope === 'workspace' && (
            <span className="shrink-0 rounded bg-sky-500/15 px-1.5 py-0.5 text-[10px] font-medium text-sky-300">
              Workspace History
            </span>
          )}
          {utcTime && <span className="shrink-0 font-mono text-[10px] text-slate-500">{utcTime}</span>}
        </div>

        <div ref={menuRef} className="relative flex shrink-0 items-center gap-1">
          {copied && <span className="text-[10px] font-medium text-emerald-400">Copied</span>}
          {activeConvId && activeId && artifactContent && (
            <button
              type="button"
              onClick={() => setReviewMode((r) => !r)}
              title="Toggle line-by-line comment mode"
              className={`inline-flex items-center gap-1 rounded-md border px-2 py-0.5 text-[10px] font-medium transition ${
                reviewMode
                  ? 'border-sky-400/50 bg-sky-500/20 text-sky-200'
                  : 'border-[#262c36] bg-[#161b22] text-slate-300 hover:border-sky-400/40 hover:text-sky-200'
              }`}
            >
              <MessageSquarePlus className="h-3 w-3" />
              {reviewMode ? 'Rendered' : 'Comment'}
              {commentCountForActive > 0 && (
                <span className="rounded-full bg-sky-500 px-1.5 text-[9px] font-semibold text-white">
                  {commentCountForActive}
                </span>
              )}
            </button>
          )}
          <button
            type="button"
            onClick={() => setMenuOpen((o) => !o)}
            title="Artifact actions"
            aria-label="Artifact actions"
            className="rounded-md p-1 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
          >
            <MoreVertical className="h-3.5 w-3.5" />
          </button>

          {menuOpen && (
            <div className="absolute right-0 top-full z-20 mt-1 w-44 rounded-lg border border-[#262c36] bg-[#161b22] py-1 shadow-xl">
              <button
                type="button"
                disabled={!artifactContent}
                onClick={() => {
                  void navigator.clipboard.writeText(artifactContent);
                  setCopied(true);
                  setMenuOpen(false);
                  window.setTimeout(() => setCopied(false), 1500);
                }}
                className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835] disabled:opacity-40"
              >
                {copied ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Copy className="h-3.5 w-3.5" />}
                Copy Markdown
              </button>
              <button
                type="button"
                onClick={() => { setShowMeta((m) => !m); setMenuOpen(false); }}
                className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835]"
              >
                <Info className="h-3.5 w-3.5" />
                {showMeta ? 'Hide Metadata' : 'Inspect Metadata'}
              </button>
              <button
                type="button"
                onClick={() => { setScope((s) => (s === 'session' ? 'workspace' : 'session')); setMenuOpen(false); }}
                className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-slate-200 hover:bg-[#212835]"
              >
                <History className="h-3.5 w-3.5" />
                {scope === 'session' ? 'Workspace History' : 'Back to Session'}
              </button>
            </div>
          )}
        </div>
      </div>

      {/* Workspace History switcher strip */}
      {scope === 'workspace' && (
        <div className="flex items-center gap-1 overflow-x-auto border-b border-[#262c36] bg-[#0d1117] px-3 py-1.5">
          {workspaceArtifacts.map((wa) => {
            const isSel = wa.artifact_id === selectedArtifactId;
            return (
              <button
                key={wa.artifact_id}
                type="button"
                onClick={() => void selectArtifact(wa.conversation_id, wa.artifact_id)}
                title={`${wa.conversation_title} · ${wa.updated_at}`}
                className={`shrink-0 rounded-md px-2 py-0.5 font-mono text-[11px] transition ${
                  isSel ? 'bg-[#212835] text-sky-300' : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
                }`}
              >
                {wa.filename}
                <span className="ml-1 text-[9px] text-slate-500">({wa.conversation_id.slice(0, 6)})</span>
              </button>
            );
          })}
          {workspaceArtifacts.length === 0 && (
            <span className="text-[11px] text-slate-500">No workspace artifacts found.</span>
          )}
        </div>
      )}

      {/* Optional Metadata drawer */}
      {showMeta && (scope === 'session' ? active : activeWsItem) && (
        <div className="space-y-1 border-b border-[#262c36] bg-[#0b0f14] px-3.5 py-2 font-mono text-[10px] text-slate-400">
          {scope === 'session' && active ? (
            <>
              <div>file: {active.relative_path} · kind: {active.artifact_kind ?? 'general'}</div>
              <div>id: {active.id} · push: {String(Boolean(active.push_to_user))}</div>
              {active.summary && <div className="font-sans text-[11px] text-slate-300">{active.summary}</div>}
            </>
          ) : activeWsItem ? (
            <>
              <div>conv: {activeWsItem.conversation_title} ({activeWsItem.conversation_id.slice(0, 8)})</div>
              <div>file: {activeWsItem.filename} · id: {activeWsItem.artifact_id}</div>
              {activeWsItem.summary && (
                <div className="font-sans text-[11px] text-slate-300">{activeWsItem.summary}</div>
              )}
            </>
          ) : null}
        </div>
      )}

      {/* Full-bleed Markdown body or Line Review */}
      <div className="min-h-0 flex-1 overflow-y-auto p-4">
        {artifactContent ? (
          reviewMode && activeConvId && activeId ? (
            <ArtifactLineReview
              conversationId={activeConvId}
              artifactId={activeId}
              filename={activeFilename}
              content={artifactContent}
            />
          ) : (
            <MarkdownView content={artifactContent} />
          )
        ) : (
          <div className="flex h-full flex-col items-center justify-center text-center text-xs text-slate-500">
            <FileText className="mb-2 h-6 w-6 text-slate-600" />
            <p>
              {scope === 'session'
                ? 'No artifacts in this conversation yet.'
                : 'Select an artifact above to view.'}
            </p>
          </div>
        )}
      </div>
    </div>
  );
}
