import { useEffect, useState } from 'react';
import { Check, Copy, FileText, History } from 'lucide-react';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { MarkdownView } from '../shared/MarkdownView';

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
  const [copied, setCopied] = useState(false);
  const [scope, setScope] = useState<'session' | 'workspace'>('session');

  useEffect(() => {
    if (scope === 'workspace' && activeWsId) {
      void loadWorkspaceArtifacts(activeWsId);
    }
  }, [scope, activeWsId, loadWorkspaceArtifacts]);

  const active = artifacts.find((a) => a.id === selectedArtifactId) ?? artifacts[0];
  const activeWsItem =
    workspaceArtifacts.find((a) => a.artifact_id === selectedArtifactId) ?? workspaceArtifacts[0];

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
      {/* Scope toggle: This Session vs Workspace History */}
      <div className="flex items-center justify-between gap-2 border-b border-[#262c36] bg-[#0b0f14] px-3 py-1.5">
        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => setScope('session')}
            className={`rounded px-2 py-0.5 text-[11px] font-medium transition ${
              scope === 'session'
                ? 'bg-[#212835] text-sky-300'
                : 'text-slate-400 hover:text-slate-200'
            }`}
          >
            This Session ({artifacts.length})
          </button>
          <button
            type="button"
            onClick={() => setScope('workspace')}
            className={`inline-flex items-center gap-1 rounded px-2 py-0.5 text-[11px] font-medium transition ${
              scope === 'workspace'
                ? 'bg-[#212835] text-sky-300'
                : 'text-slate-400 hover:text-slate-200'
            }`}
          >
            <History className="h-3 w-3" />
            Workspace History
          </button>
        </div>
        {(scope === 'session' ? active?.updated_at : activeWsItem?.updated_at) && (
          <span className="font-mono text-[10px] text-slate-500">
            {(scope === 'session' ? active!.updated_at : activeWsItem!.updated_at)
              .replace('T', ' ')
              .slice(0, 19)}
            Z
          </span>
        )}
      </div>

      {/* Artifact switcher strip */}
      <div className="flex items-center justify-between gap-2 border-b border-[#262c36] px-3 py-2">
        <div className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
          {scope === 'session'
            ? artifacts.map((a) => {
                const isSel = a.id === active?.id;
                return (
                  <button
                    key={a.id}
                    type="button"
                    onClick={() => activeConvId && void selectArtifact(activeConvId, a.id)}
                    className={`shrink-0 rounded-md px-2.5 py-1 font-mono text-[11px] transition ${
                      isSel
                        ? 'bg-[#212835] text-sky-300'
                        : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
                    }`}
                  >
                    {a.filename}
                  </button>
                );
              })
            : workspaceArtifacts.map((wa) => {
                const isSel = wa.artifact_id === selectedArtifactId;
                return (
                  <button
                    key={wa.artifact_id}
                    type="button"
                    onClick={() => void selectArtifact(wa.conversation_id, wa.artifact_id)}
                    title={`${wa.conversation_title} · ${wa.updated_at}`}
                    className={`shrink-0 rounded-md px-2.5 py-1 font-mono text-[11px] transition ${
                      isSel
                        ? 'bg-[#212835] text-sky-300'
                        : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
                    }`}
                  >
                    {wa.filename}
                    <span className="ml-1 text-[9px] text-slate-500">
                      ({wa.conversation_id.slice(0, 6)})
                    </span>
                  </button>
                );
              })}
        </div>

        <button
          type="button"
          onClick={() => {
            void navigator.clipboard.writeText(artifactContent);
            setCopied(true);
            window.setTimeout(() => setCopied(false), 1500);
          }}
          className="rounded-md p-1.5 text-slate-400 hover:bg-[#212835] hover:text-slate-100"
          title="Copy Markdown source"
        >
          {copied ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Copy className="h-3.5 w-3.5" />}
        </button>
      </div>

      {/* Rendered Markdown body */}
      <div className="min-h-0 flex-1 overflow-y-auto p-4">
        {artifactContent ? (
          <MarkdownView content={artifactContent} />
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
