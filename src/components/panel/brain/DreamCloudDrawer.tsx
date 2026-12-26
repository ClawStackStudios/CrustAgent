import { useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import { Brain, Search, Sparkles, X } from 'lucide-react';
import type { BrainEntryRecord, BrainTier } from '../../../lib/types';
import { CollapsibleSection } from '../CollapsibleSection';
import { DreamTabView } from '../DreamTabView';
import { BrainEntryCard } from './BrainEntryCard';
import { REGION_VIBES } from './brainVibes';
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
  const [query, setQuery] = useState('');

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [onClose]);

  useEffect(() => {
    setQuery('');
  }, [region]);

  useEffect(() => {
    if (focusedId && storyEntries.some((entry) => entry.id === focusedId)) {
      setEntriesOpen(true);
    }
  }, [focusedId, storyEntries]);

  const normalizedQuery = query.trim().toLowerCase();

  const filteredChapters = useMemo(() => {
    if (!normalizedQuery) return chapters;
    return chapters.filter(
      (ch) =>
        ch.title.toLowerCase().includes(normalizedQuery) ||
        ch.body.toLowerCase().includes(normalizedQuery),
    );
  }, [chapters, normalizedQuery]);

  const filteredStoryEntries = useMemo(() => {
    if (!normalizedQuery) return storyEntries;
    return storyEntries.filter(
      (e) =>
        e.summary.toLowerCase().includes(normalizedQuery) ||
        e.content.toLowerCase().includes(normalizedQuery) ||
        e.id.toLowerCase().includes(normalizedQuery),
    );
  }, [storyEntries, normalizedQuery]);

  const filteredPromotedEntries = useMemo(() => {
    if (!normalizedQuery) return promotedEntries;
    return promotedEntries.filter(
      (e) =>
        e.summary.toLowerCase().includes(normalizedQuery) ||
        e.content.toLowerCase().includes(normalizedQuery) ||
        (e.source_project ?? '').toLowerCase().includes(normalizedQuery),
    );
  }, [promotedEntries, normalizedQuery]);

  const vibe = REGION_VIBES[region];
  const HeaderIcon = region === 'dream' ? Sparkles : Brain;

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

  return createPortal(
    <div
      className={`fixed inset-0 z-50 flex items-center justify-center p-4 sm:p-6 ${vibe.backdropClass}`}
      onClick={onClose}
      role="dialog"
      aria-modal="true"
      aria-label={`${vibe.title} memory window`}
    >
      <div
        onClick={(e) => e.stopPropagation()}
        style={{ backgroundImage: vibe.auraStyle }}
        className={`brain-cloud-bloom relative flex h-[78vh] max-h-[760px] w-full max-w-3xl flex-col overflow-hidden rounded-[28px] border backdrop-blur-xl ${vibe.shellClass}`}
      >
        {/* Subtle breathing aurora layer strictly in Dream mode */}
        {region === 'dream' && (
          <div
            aria-hidden="true"
            className="brain-breathe pointer-events-none absolute -top-24 left-1/2 h-56 w-[80%] -translate-x-1/2 rounded-full bg-violet-400/18 blur-3xl"
          />
        )}

        {/* Header */}
        <div className="relative flex flex-wrap items-start justify-between gap-3 border-b border-white/10 px-6 pb-4 pt-5">
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <span className={`h-2 w-2 rounded-full ${vibe.dot}`} />
              <span className="text-[10px] font-semibold uppercase tracking-[0.14em] text-slate-300/80">
                {vibe.kicker}
              </span>
            </div>
            <div className="mt-1 flex items-center gap-2">
              <HeaderIcon className="h-4 w-4 text-slate-200/85" />
              <h2 className="text-base font-semibold tracking-tight text-slate-100">
                {vibe.title}
              </h2>
            </div>
            <p className="mt-0.5 text-xs text-slate-400">{vibe.subtitle}</p>
          </div>

          <div className="flex items-center gap-2">
            <div className="inline-flex gap-1 rounded-full border border-white/10 bg-black/25 p-1 text-[11px]">
              {(['hippocampus', 'cortex', 'dream'] as BrainRegion[]).map((id) => (
                <button
                  key={id}
                  type="button"
                  onClick={() => onSelectRegion(id)}
                  className={`rounded-full px-3 py-1 font-medium transition ${
                    region === id
                      ? REGION_VIBES[id].pillActiveClass
                      : 'text-slate-400 hover:text-slate-100'
                  }`}
                >
                  {REGION_VIBES[id].pillLabel}
                </button>
              ))}
            </div>
            <button
              type="button"
              onClick={onClose}
              aria-label="Close memory window"
              className="rounded-full border border-white/10 bg-white/5 p-1.5 text-slate-300 transition hover:bg-white/12 hover:text-white"
            >
              <X className="h-4 w-4" />
            </button>
          </div>
        </div>

        {/* Optional client-side filter bar for Memories & Long-Term */}
        {region !== 'dream' && (
          <div className="relative border-b border-white/6 px-6 py-2.5">
            <div className="relative max-w-sm">
              <Search className="pointer-events-none absolute left-3 top-2 h-3.5 w-3.5 text-slate-500" />
              <input
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder={vibe.searchPlaceholder}
                className="w-full rounded-full border border-white/10 bg-black/25 py-1.5 pl-8 pr-3 text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400/50 focus:outline-none"
              />
            </div>
          </div>
        )}

        {/* Airy scrollable content */}
        <div className="relative min-h-0 flex-1 overflow-y-auto px-6 py-5">
          {region === 'dream' && (
            <div className="mx-auto max-w-2xl">
              <DreamTabView />
            </div>
          )}

          {region === 'hippocampus' && (
            <div className="mx-auto max-w-2xl space-y-5">
              <StoryChapterCards
                activeConvId={activeConvId}
                sessionStoryMd={sessionStoryMd}
                chapters={filteredChapters}
                highlightedId={focusedId}
              />
              <CollapsibleSection
                title="Project Entries"
                count={filteredStoryEntries.length}
                open={entriesOpen}
                onToggle={() => setEntriesOpen((o) => !o)}
              >
                {filteredStoryEntries.length === 0 ? (
                  <div className="rounded-2xl border border-dashed border-violet-300/20 p-5 text-center text-xs text-slate-400">
                    {normalizedQuery
                      ? 'No memory entries match that filter.'
                      : 'No workspace trail entries yet. Promote durable notes to Long-Term or prune noise.'}
                  </div>
                ) : (
                  <div className="space-y-3">
                    {filteredStoryEntries.map((entry) => renderEntryCard(entry, 'story'))}
                  </div>
                )}
              </CollapsibleSection>
            </div>
          )}

          {region === 'cortex' &&
            (filteredPromotedEntries.length === 0 ? (
              <div className="mx-auto mt-8 max-w-md rounded-2xl border border-dashed border-emerald-400/25 p-6 text-center text-xs text-slate-400">
                {normalizedQuery
                  ? 'No long-term invariants match that filter.'
                  : 'No crystallized Long-Term invariants yet. Promote validated entries across independent sessions into global/promoted.md.'}
              </div>
            ) : (
              <div className="grid grid-cols-1 gap-3.5 md:grid-cols-2">
                {filteredPromotedEntries.map((entry) => renderEntryCard(entry, 'promoted'))}
              </div>
            ))}
        </div>
      </div>
    </div>,
    document.body,
  );
}
