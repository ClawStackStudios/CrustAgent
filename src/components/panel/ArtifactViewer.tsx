import { useState } from 'react';
import { Check, Copy, FileText } from 'lucide-react';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { MarkdownView } from '../shared/MarkdownView';

export function ArtifactViewer() {
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const { artifacts, selectedArtifactId, artifactContent, selectArtifact } = useBrainPanelStore();
  const [copied, setCopied] = useState(false);

  if (!activeConvId || artifacts.length === 0) {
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

  const active = artifacts.find((a) => a.id === selectedArtifactId) ?? artifacts[0];

  return (
    <div className="flex h-full flex-col">
      {/* Artifact switcher strip */}
      <div className="flex items-center justify-between gap-2 border-b border-[#262c36] px-3 py-2">
        <div className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
          {artifacts.map((a) => {
            const isSel = a.id === active?.id;
            return (
              <button
                key={a.id}
                type="button"
                onClick={() => void selectArtifact(activeConvId, a.id)}
                className={`shrink-0 rounded-md px-2.5 py-1 font-mono text-[11px] transition ${
                  isSel
                    ? 'bg-[#212835] text-sky-300'
                    : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
                }`}
              >
                {a.filename}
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
        <MarkdownView content={artifactContent} />
      </div>
    </div>
  );
}
