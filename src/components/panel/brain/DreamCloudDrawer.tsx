import { useEffect, useState } from 'react';
import { X } from 'lucide-react';
import type { BrainEntryRecord, BrainTier } from '../../../lib/types';
import { CollapsibleSection } from '../CollapsibleSection';
import { DreamTabView } from '../DreamTabView';
import { BrainEntryCard } from './BrainEntryCard';
import type { BrainRegion, StoryChapter } from './memoryDotLayout';
import { StoryChapterCards } from './StoryChapterCards';

interface DreamCloudDrawerProps {
  region: BrainRegion;
  focusedId: string | null;
  activeWsId: string;
  activeConvId: string | null;
  sessionStoryMd: string | null;
  chapters: StoryChapter[];
  storyEntries: BrainEntryRecord[];
  promotedEntries: BrainEntryRecord[];
  busyEntryId: string | null;
  onSelectRegion: (region: BrainRegion) => void;
  onClose: () => void;
  onPromote: (entry: BrainEntryRecord) => void;
  onForget: (tier: BrainTier, entryId: string) => Promise<void>;
}

const REGION_META: Record<BrainRegion, { title: string; subtitle: string; dot: string; halo: string }> = {
  hippocampus: {
    title: 'Hippocampus',
    subtitle: 'Story & Working Trail',
    dot: 'bg-cyan-400 shadow-[0_0_8px_rgba(34,211,238,0.7)]',
    halo: 'radial-gradient(ellipse at 50% 0%, rgba(167,139,250,0.16), rgba(34,211,238,0.06) 45%, transparent 75%)',
  },
  cortex: {
    title: 'Neocortex',
    subtitle: 'Long-Term Invariants',
    dot: 'bg-emerald-400 shadow-[0_0_8px_rgba(52,211,153,0.7)]',
    halo: 'radial-gradient(ellipse at 50% 0%, rgba(52,211,153,0.16), rgba(56,189,248,0.06) 45%, transparent 75%)',
  },
  dream: {
    title: 'REM · Dream',
    subtitle: 'Corpus Consolidation',
    dot: 'bg-violet-300 shadow-[0_0_8px_rgba(196,181,253,0.7)]',
    halo: 'radial-gradient(ellipse at 50% 0%, rgba(196,181,253,0.2), rgba(139,92,246,0.07) 45%, transparent 75%)',
  },
};

export function DreamCloudDrawer({
  region,
  focusedId,
  activeConvId,
  sessionStoryMd,
  chapters,
  storyEntries,
  promotedEntries,
  busyEntryId,
  onSelectRegion,
  onClose,
  onPromote,
  onForget,
}: DreamCloudDrawerProps) {
  const [entriesOpen, setEntriesOpen] = useState(true);
  const [confirmForgetId, setConfirmForgetId] = useState<string | null>(null);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [onClose]);

  useEffect(() => {
    if (focusedId && storyEntries.some((entry) => entry.id === focusedId)) {
      setEntriesOpen(true);
    }
  }, [focusedId, storyEntries]);

  const meta = REGION_META[region];

  const renderEntryCard = (entry: BrainEntryRecord, tier: BrainTier) => (
    <BrainEntryCard
      key={entry.id}
      entry={entry}
      tier={tier}
      busy={busyEntryId === entry.id}
      confirmingForget={confirmForgetId === entry.id}
      highlighted={focusedId === entry.id}
      onPromote={() => onPromote(entry)}
      onRequestForget={() => setConfirmForgetId(entry.id)}
      onConfirmForget={async () => {
        setConfirmForgetId(null);
        await onForget(tier, entry.id);
      }}
      onCancelForget={() => setConfirmForgetId(null)}
    />
  );

  return (
    <div
      className="absolute inset-0 z-30 flex flex-col justify-end p-2.5 sm:p-3"
      onClick={onClose}
      role="dialog"
      aria-modal="true"
      aria-label={`${meta.title} memory drawer`}
    >
      <div
        onClick={(e) => e.stopPropagation()}
        style={{ backgroundImage: meta.halo }}
        className="brain-cloud-bloom flex max-h-[92%] min-h-[58%] flex-col overflow-hidden rounded-3xl border border-[#344055]/80 bg-[#101622]/90 shadow-[0_20px_50px_rgba(2,6,23,0.72),inset_0_1px_0_rgba(255,255,255,0.06)] backdrop-blur-md"
      >
        {/* Header */}
        <div className="flex items-start justify-between gap-2 border-b border-[#252f41]/80 px-4 pb-3 pt-3.5">
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <span className={`h-2 w-2 rounded-full ${meta.dot}`} />
              <h3 className="text-xs font-semibold tracking-wide text-slate-100">{meta.title}</h3>
              <span className="text-[10px] text-slate-400">{meta.subtitle}</span>
            </div>
            <div className="mt-2 inline-flex gap-1 rounded-full border border-[#263042] bg-[#0b1019]/70 p-0.5 text-[10px]">
              {(['hippocampus', 'cortex', 'dream'] as BrainRegion[]).map((id) => (
                <button
                  key={id}
                  type="button"
                  onClick={() => onSelectRegion(id)}
                  className={`rounded-full px-2 py-0.5 capitalize transition ${
                    region === id
                      ? 'bg-[#202a3d] text-slate-100'
                      : 'text-slate-400 hover:text-slate-200'
                  }`}
                >
                  {id === 'cortex' ? 'Long-Term' : id === 'hippocampus' ? 'Story' : 'Dream'}
                </button>
              ))}
            </div>
          </div>

          <button
            type="button"
            onClick={onClose}
            aria-label="Close memory drawer"
            className="rounded-full p-1.5 text-slate-400 transition hover:bg-[#1e2736] hover:text-slate-100"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        {/* Scrollable body */}
        <div className="min-h-0 flex-1 space-y-3 overflow-y-auto px-4 py-3.5">
          {region === 'dream' && <DreamTabView />}

          {region === 'hippocampus' && (
            <>
              <StoryChapterCards
                activeConvId={activeConvId}
                sessionStoryMd={sessionStoryMd}
                chapters={chapters}
                highlightedId={focusedId}
              />
              <CollapsibleSection
                title="Project Entries"
                count={storyEntries.length}
                open={entriesOpen}
                onToggle={() => setEntriesOpen((o) => !o)}
              >
                {storyEntries.length === 0 ? (
                  <div className="rounded-xl border border-dashed border-[#262c36] p-4 text-center text-xs text-slate-500">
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

          {region === 'cortex' &&
            (promotedEntries.length === 0 ? (
              <div className="rounded-2xl border border-dashed border-[#262c36] p-5 text-center text-xs text-slate-500">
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
    </div>
  );
}
