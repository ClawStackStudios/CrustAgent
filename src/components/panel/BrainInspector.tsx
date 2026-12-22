import { useEffect, useState } from 'react';
import { ArrowUpCircle, Brain, Trash2 } from 'lucide-react';
import type { BrainEntryRecord, BrainTier } from '../../lib/types';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { MarkdownView } from '../shared/MarkdownView';
import { StatusPill } from '../shared/StatusPill';
import { CollapsibleSection } from './CollapsibleSection';
import { DreamTabView } from './DreamTabView';

export function BrainInspector() {
  const activeWsId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const { brain, sessionStoryMd, loadSessionStory, busyEntryId, promoteEntry, forgetEntry } =
    useBrainPanelStore();
  const [subTab, setSubTab] = useState<'story' | 'promoted' | 'dream'>('story');
  const [rawStory, setRawStory] = useState(false);
  const [entriesOpen, setEntriesOpen] = useState(true);
  const [confirmForgetId, setConfirmForgetId] = useState<string | null>(null);

  useEffect(() => {
    if (activeConvId) {
      void loadSessionStory(activeConvId);
    }
  }, [activeConvId, loadSessionStory]);

  if (!activeWsId) {
    return (
      <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
        <Brain className="mb-2 h-6 w-6 text-slate-600" />
        <p>Select a workspace to inspect its living Brain &amp; Story.</p>
      </div>
    );
  }

  const storyEntries = brain?.story_entries ?? [];
  const promotedEntries = brain?.promoted_entries ?? [];

  const renderEntryCard = (entry: BrainEntryRecord, tier: BrainTier) => (
    <BrainEntryCard
      key={entry.id}
      entry={entry}
      tier={tier}
      busy={busyEntryId === entry.id}
      confirmingForget={confirmForgetId === entry.id}
      onPromote={() => void promoteEntry(activeWsId, entry.id, entry.summary, entry.content)}
      onRequestForget={() => setConfirmForgetId(entry.id)}
      onConfirmForget={async () => {
        setConfirmForgetId(null);
        await forgetEntry(tier, activeWsId, entry.id);
      }}
      onCancelForget={() => setConfirmForgetId(null)}
    />
  );

  return (
    <div className="flex h-full flex-col">
      {/* Phase tabs: Story -> Long-Term -> Dream */}
      <div className="grid grid-cols-3 gap-1 border-b border-[#262c36] p-2">
        <button
          type="button"
          onClick={() => setSubTab('story')}
          className={`rounded-md px-2 py-1.5 text-[11px] font-medium transition ${
            subTab === 'story'
              ? 'bg-[#212835] text-slate-100'
              : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
          }`}
        >
          Story
        </button>
        <button
          type="button"
          onClick={() => setSubTab('promoted')}
          className={`rounded-md px-2 py-1.5 text-[11px] font-medium transition ${
            subTab === 'promoted'
              ? 'bg-[#212835] text-emerald-200'
              : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
          }`}
        >
          Long-Term
        </button>
        <button
          type="button"
          onClick={() => setSubTab('dream')}
          className={`rounded-md px-2 py-1.5 text-[11px] font-medium transition ${
            subTab === 'dream'
              ? 'bg-[#212835] text-violet-200'
              : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
          }`}
        >
          Dream
        </button>
      </div>

      {/* Tab body */}
      <div className="min-h-0 flex-1 space-y-3 overflow-y-auto p-3.5">
        {subTab === 'dream' && <DreamTabView />}

        {subTab === 'story' && (
          <>
            <div className="rounded-lg border border-[#262c36] bg-[#0d1117] p-3">
              <div className="mb-2 flex items-center justify-between gap-2 border-b border-[#1d222b] pb-1.5">
                <div className="flex items-center gap-1.5">
                  <span className="text-[11px] font-semibold text-slate-200">Session Story</span>
                  <span className="font-mono text-[10px] text-slate-500">story.md</span>
                </div>
                {sessionStoryMd && (
                  <div className="inline-flex rounded border border-[#262c36] bg-[#161b22] p-0.5 text-[10px]">
                    <button
                      type="button"
                      onClick={() => setRawStory(false)}
                      className={`rounded px-1.5 py-0.5 transition ${!rawStory ? 'bg-[#212835] text-slate-100' : 'text-slate-400 hover:text-slate-200'}`}
                    >
                      Rendered
                    </button>
                    <button
                      type="button"
                      onClick={() => setRawStory(true)}
                      className={`rounded px-1.5 py-0.5 transition ${rawStory ? 'bg-[#212835] text-slate-100' : 'text-slate-400 hover:text-slate-200'}`}
                    >
                      Raw
                    </button>
                  </div>
                )}
              </div>

              {!activeConvId ? (
                <p className="text-xs text-slate-500">Select a conversation to view its story.md.</p>
              ) : !sessionStoryMd ? (
                <p className="text-xs text-slate-500">
                  No session story recorded yet. Append-only entries appear here as the agent works.
                </p>
              ) : rawStory ? (
                <pre className="whitespace-pre-wrap font-mono text-[11px] leading-relaxed text-slate-300">
                  {sessionStoryMd}
                </pre>
              ) : (
                <MarkdownView content={sessionStoryMd} className="text-xs" />
              )}
            </div>

            <CollapsibleSection
              title="Project Entries"
              count={storyEntries.length}
              open={entriesOpen}
              onToggle={() => setEntriesOpen((o) => !o)}
            >
              {storyEntries.length === 0 ? (
                <div className="rounded-lg border border-dashed border-[#262c36] p-4 text-center text-xs text-slate-500">
                  No workspace trail entries yet. Promote durable notes to Long-Term or prune noise.
                </div>
              ) : (
                <div className="space-y-2.5">
                  {storyEntries.map((entry) => renderEntryCard(entry, 'story'))}
                </div>
              )}
            </CollapsibleSection>
          </>
        )}

        {subTab === 'promoted' &&
          (promotedEntries.length === 0 ? (
            <div className="rounded-lg border border-dashed border-[#262c36] p-5 text-center text-xs text-slate-500">
              No crystallized Long-Term invariants yet. Promote validated entries across independent
              sessions into <span className="font-mono text-slate-400">global/promoted.md</span>.
            </div>
          ) : (
            <div className="space-y-2.5">
              {promotedEntries.map((entry) => renderEntryCard(entry, 'promoted'))}
            </div>
          ))}
      </div>
    </div>
  );
}

function BrainEntryCard({
  entry,
  tier,
  busy,
  confirmingForget,
  onPromote,
  onRequestForget,
  onConfirmForget,
  onCancelForget,
}: {
  entry: BrainEntryRecord;
  tier: BrainTier;
  busy: boolean;
  confirmingForget: boolean;
  onPromote: () => void;
  onRequestForget: () => void;
  onConfirmForget: () => void;
  onCancelForget: () => void;
}) {
  return (
    <div className="group rounded-lg border border-[#262c36] bg-[#0d1117] p-3">
      <div className="flex items-start justify-between gap-2">
        <div className="min-w-0">
          <div className="flex items-center gap-1.5">
            <StatusPill tone={entry.status === 'verified' ? 'emerald' : 'cyan'}>
              {entry.status === 'verified' ? 'Verified' : 'Open'}
            </StatusPill>
            <span className="font-mono text-[10px] text-slate-500">{entry.id}</span>
          </div>
          <h4 className="mt-1.5 text-xs font-semibold text-slate-100">{entry.summary}</h4>
        </div>

        <div className="flex shrink-0 items-center gap-1">
          {tier === 'story' && (
            <button
              type="button"
              disabled={busy}
              onClick={onPromote}
              className="rounded p-1 text-slate-400 transition hover:bg-sky-500/15 hover:text-sky-300 disabled:opacity-40"
              title="Promote to Global Promoted Memory"
            >
              <ArrowUpCircle className="h-3.5 w-3.5" />
            </button>
          )}
          {confirmingForget ? (
            <div className="flex items-center gap-1">
              <button
                type="button"
                disabled={busy}
                onClick={onConfirmForget}
                className="rounded bg-red-500/20 px-1.5 py-0.5 text-[10px] font-semibold text-red-300 hover:bg-red-500/30"
              >
                Hard Delete
              </button>
              <button
                type="button"
                onClick={onCancelForget}
                className="rounded px-1 py-0.5 text-[10px] text-slate-400 hover:text-slate-200"
              >
                Cancel
              </button>
            </div>
          ) : (
            <button
              type="button"
              disabled={busy}
              onClick={onRequestForget}
              className="rounded p-1 text-slate-500 transition hover:bg-red-500/15 hover:text-red-300 disabled:opacity-40"
              title="Hard Forget (permanent delete)"
            >
              <Trash2 className="h-3.5 w-3.5" />
            </button>
          )}
        </div>
      </div>

      <p className="mt-1.5 whitespace-pre-wrap text-xs leading-relaxed text-slate-300">
        {entry.content}
      </p>
      <div className="mt-2 flex flex-wrap items-center gap-x-3 gap-y-1 font-mono text-[10px] text-slate-500">
        <span title={`Created: ${entry.created_at}`}>
          created {entry.created_at.replace('T', ' ').slice(0, 19)}Z
        </span>
        {entry.updated_at !== entry.created_at && (
          <span title={`Updated: ${entry.updated_at}`}>
            updated {entry.updated_at.replace('T', ' ').slice(0, 19)}Z
          </span>
        )}
        {entry.conversation_id && (
          <span className="rounded bg-[#161b22] px-1.5 py-0.5 text-slate-400">
            session:{entry.conversation_id.slice(0, 8)}
          </span>
        )}
        {entry.artifact_refs.map((refName) => (
          <span
            key={refName}
            className="rounded bg-sky-500/10 px-1.5 py-0.5 text-sky-300"
          >
            {refName}
          </span>
        ))}
        {entry.source_project && <span>from {entry.source_project}</span>}
      </div>
    </div>
  );
}
