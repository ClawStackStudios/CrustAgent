import { useEffect, useRef, useState } from 'react';
import { ChevronDown, ChevronRight } from 'lucide-react';
import { MarkdownView } from '../../shared/MarkdownView';
import type { StoryChapter } from './memoryDotLayout';

interface StoryChapterCardsProps {
  activeConvId: string | null;
  sessionStoryMd: string | null;
  chapters: StoryChapter[];
  highlightedId?: string | null;
}

export function StoryChapterCards({
  activeConvId,
  sessionStoryMd,
  chapters,
  highlightedId = null,
}: StoryChapterCardsProps) {
  const [rawStory, setRawStory] = useState(false);
  const [openIds, setOpenIds] = useState<Record<string, boolean>>({});
  const highlightedRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    if (!highlightedId) return;
    setOpenIds((prev) => ({ ...prev, [highlightedId]: true }));
    highlightedRef.current?.scrollIntoView({ behavior: 'smooth', block: 'center' });
  }, [highlightedId]);

  const isChapterOpen = (id: string, index: number) =>
    openIds[id] ?? (index === 0 || id === highlightedId);

  const toggleChapter = (id: string, index: number) => {
    const current = isChapterOpen(id, index);
    setOpenIds((prev) => ({ ...prev, [id]: !current }));
  };

  return (
    <div className="rounded-2xl border border-[#262c36] bg-[#0d1117]/80 p-3">
      <div className="mb-2 flex items-center justify-between gap-2 border-b border-[#1d222b] pb-1.5">
        <div className="flex items-center gap-1.5">
          <span className="text-[11px] font-semibold text-slate-200">Session Story</span>
          <span className="font-mono text-[10px] text-slate-500">story.md</span>
          {chapters.length > 0 && (
            <span className="rounded bg-[#161b22] px-1.5 py-0.5 font-mono text-[10px] text-violet-300">
              {chapters.length} ch
            </span>
          )}
        </div>
        {sessionStoryMd && (
          <div className="inline-flex rounded-lg border border-[#262c36] bg-[#161b22] p-0.5 text-[10px]">
            <button
              type="button"
              onClick={() => setRawStory(false)}
              className={`rounded-md px-1.5 py-0.5 transition ${
                !rawStory ? 'bg-[#212835] text-slate-100' : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              Rendered
            </button>
            <button
              type="button"
              onClick={() => setRawStory(true)}
              className={`rounded-md px-1.5 py-0.5 transition ${
                rawStory ? 'bg-[#212835] text-slate-100' : 'text-slate-400 hover:text-slate-200'
              }`}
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
      ) : chapters.length > 0 ? (
        <div className="space-y-2">
          {chapters.map((chapter, idx) => {
            const open = isChapterOpen(chapter.id, idx);
            const active = chapter.id === highlightedId;
            return (
              <div
                key={chapter.id}
                ref={active ? highlightedRef : null}
                className={`overflow-hidden rounded-xl border transition ${
                  active
                    ? 'border-violet-400/60 bg-[#141a28] ring-1 ring-violet-400/40'
                    : 'border-[#242c3a] bg-[#131924]/70'
                }`}
              >
                <button
                  type="button"
                  onClick={() => toggleChapter(chapter.id, idx)}
                  aria-expanded={open}
                  className="flex w-full items-center justify-between gap-2 px-3 py-2 text-left text-[11px] font-medium text-slate-200 transition hover:bg-[#1a2232]"
                >
                  <span className="truncate">{chapter.title}</span>
                  <span className="flex shrink-0 items-center gap-1.5">
                    {idx === 0 && (
                      <span className="rounded bg-violet-500/15 px-1.5 py-0.5 font-mono text-[9px] text-violet-300">
                        latest
                      </span>
                    )}
                    {open ? (
                      <ChevronDown className="h-3.5 w-3.5 text-slate-400" />
                    ) : (
                      <ChevronRight className="h-3.5 w-3.5 text-slate-400" />
                    )}
                  </span>
                </button>
                {open && (
                  <div className="border-t border-[#242c3a]/70 px-3 py-2">
                    <MarkdownView content={chapter.body || '*Empty chapter*'} className="text-xs" />
                  </div>
                )}
              </div>
            );
          })}
        </div>
      ) : (
        <MarkdownView content={sessionStoryMd} className="text-xs" />
      )}
    </div>
  );
}
