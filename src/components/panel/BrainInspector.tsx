import { useEffect, useMemo, useState } from 'react';
import { Brain, Sparkles } from 'lucide-react';
import type { BrainEntryRecord, BrainTier } from '../../lib/types';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { BrainNodeMap } from './brain/BrainNodeMap';
import { DreamCloudDrawer } from './brain/DreamCloudDrawer';
import {
  layoutCortexDots,
  layoutHippocampusDots,
  parseStoryChapters,
  type BrainRegion,
} from './brain/memoryDotLayout';

export function BrainInspector() {
  const activeWsId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const { brain, sessionStoryMd, loadSessionStory, busyEntryId, promoteEntry, forgetEntry } =
    useBrainPanelStore();
  const dreamProgress = useChatStreamStore((s) => s.dreamProgress);

  const [drawerRegion, setDrawerRegion] = useState<BrainRegion | null>(null);
  const [focusedId, setFocusedId] = useState<string | null>(null);

  useEffect(() => {
    if (activeConvId) {
      void loadSessionStory(activeConvId);
    }
  }, [activeConvId, loadSessionStory]);

  const storyEntries = brain?.story_entries ?? [];
  const promotedEntries = brain?.promoted_entries ?? [];
  const chapters = useMemo(() => parseStoryChapters(sessionStoryMd), [sessionStoryMd]);
  const cortexLayout = useMemo(() => layoutCortexDots(promotedEntries), [promotedEntries]);
  const hippoLayout = useMemo(
    () => layoutHippocampusDots(storyEntries, chapters),
    [storyEntries, chapters],
  );

  if (!activeWsId) {
    return (
      <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
        <Brain className="mb-2 h-6 w-6 text-slate-600" />
        <p>Select a workspace to inspect its living Brain &amp; Story.</p>
      </div>
    );
  }

  const openRegion = (region: BrainRegion, dotId?: string) => {
    setDrawerRegion(region);
    setFocusedId(dotId ?? null);
  };

  const handlePromote = (entry: BrainEntryRecord) => {
    void promoteEntry(activeWsId, entry.id, entry.summary, entry.content);
  };

  const handleForget = async (tier: BrainTier, entryId: string) => {
    await forgetEntry(tier, activeWsId, entryId);
  };

  const dreamRunning = Boolean(dreamProgress?.running);

  return (
    <div className="relative flex h-full flex-col overflow-hidden bg-[#0d1117]">
      {/* Interactive anatomical brain stage */}
      <div
        className={`flex min-h-0 flex-1 flex-col items-center justify-center px-3 py-4 transition-all duration-300 ease-out ${
          drawerRegion ? 'scale-95 opacity-45 blur-[1px]' : 'scale-100 opacity-100'
        }`}
      >
        <div className="mb-2 flex items-center gap-1.5 text-[10px] font-medium uppercase tracking-[0.16em] text-slate-500">
          <Sparkles className="h-3 w-3 text-violet-400/70" />
          <span>Living Memory Map</span>
        </div>

        <BrainNodeMap
          cortexDots={cortexLayout.dots}
          cortexOverflow={cortexLayout.overflow}
          hippocampusDots={hippoLayout.dots}
          hippocampusOverflow={hippoLayout.overflow}
          dreamRunning={dreamRunning}
          dreamHasReport={Boolean(dreamProgress && dreamProgress.steps.length > 0)}
          activeRegion={drawerRegion}
          onSelectRegion={openRegion}
        />

        {/* Compact region selector chips */}
        <div className="mt-4 grid w-full max-w-[340px] grid-cols-3 gap-2">
          <RegionChip
            label="Story"
            meta={`${storyEntries.length + chapters.length}`}
            dotClass="bg-cyan-400"
            toneClass="hover:border-cyan-400/40 hover:bg-cyan-500/5"
            onClick={() => openRegion('hippocampus')}
          />
          <RegionChip
            label="Long-Term"
            meta={`${promotedEntries.length}`}
            dotClass="bg-emerald-400"
            toneClass="hover:border-emerald-400/40 hover:bg-emerald-500/5"
            onClick={() => openRegion('cortex')}
          />
          <RegionChip
            label="Dream"
            meta={dreamRunning ? 'live' : 'REM'}
            dotClass="bg-violet-300"
            toneClass="hover:border-violet-400/40 hover:bg-violet-500/5"
            onClick={() => openRegion('dream')}
          />
        </div>

        <p className="mt-3 text-center text-[11px] text-slate-500">
          Click a region or memory dot to open its Dream-Cloud drawer.
        </p>
      </div>

      {/* Frosted Dream-Cloud overlay drawer */}
      {drawerRegion && (
        <DreamCloudDrawer
          region={drawerRegion}
          focusedId={focusedId}
          activeWsId={activeWsId}
          activeConvId={activeConvId}
          sessionStoryMd={sessionStoryMd}
          chapters={chapters}
          storyEntries={storyEntries}
          promotedEntries={promotedEntries}
          busyEntryId={busyEntryId}
          onSelectRegion={(region) => openRegion(region)}
          onClose={() => {
            setDrawerRegion(null);
            setFocusedId(null);
          }}
          onPromote={handlePromote}
          onForget={handleForget}
        />
      )}
    </div>
  );
}

function RegionChip({
  label,
  meta,
  dotClass,
  toneClass,
  onClick,
}: {
  label: string;
  meta: string;
  dotClass: string;
  toneClass: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={`flex flex-col items-start rounded-xl border border-[#242c3a] bg-[#131924]/75 px-2.5 py-2 text-left transition ${toneClass}`}
    >
      <div className="flex w-full items-center justify-between gap-1">
        <span className={`h-1.5 w-1.5 rounded-full ${dotClass}`} />
        <span className="font-mono text-[10px] text-slate-400">{meta}</span>
      </div>
      <span className="mt-1 text-[11px] font-medium text-slate-200">{label}</span>
    </button>
  );
}
