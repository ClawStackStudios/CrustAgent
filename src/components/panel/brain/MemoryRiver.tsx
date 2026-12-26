import { useEffect, useMemo, useState } from 'react';
import { BookOpen, FileText, Layers } from 'lucide-react';
import type { BrainEntryRecord } from '../../../lib/types';
import { MarkdownView } from '../../shared/MarkdownView';
import { parseStoryChapters, type StoryChapter } from './memoryDotLayout';

type RiverSource = 'session' | 'project' | 'entries';

interface MemoryRiverProps {
  activeConvId: string | null;
  sessionStoryMd: string | null;
  projectStoryMd: string;
  sessionChapters: StoryChapter[];
  storyEntries: BrainEntryRecord[];
  query: string;
  highlightedId?: string | null;
  renderEntryCard: (entry: BrainEntryRecord) => React.ReactNode;
}

function filterChapters(chapters: StoryChapter[], normalizedQuery: string): StoryChapter[] {
  if (!normalizedQuery) return chapters;
  return chapters.filter(
    (ch) =>
      ch.title.toLowerCase().includes(normalizedQuery) ||
      ch.body.toLowerCase().includes(normalizedQuery),
  );
}

function isDraftTitle(title: string): boolean {
  return /\bdraft\b/i.test(title);
}

export function MemoryRiver({
  activeConvId,
  sessionStoryMd,
  projectStoryMd,
  sessionChapters,
  storyEntries,
  query,
  highlightedId = null,
  renderEntryCard,
}: MemoryRiverProps) {
  const [source, setSource] = useState<RiverSource>('session');
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [rawView, setRawView] = useState(false);

  const normalizedQuery = query.trim().toLowerCase();

  const projectChapters = useMemo(
    () => parseStoryChapters(projectStoryMd || null),
    [projectStoryMd],
  );

  const activeChapters = useMemo(() => {
    const raw = source === 'project' ? projectChapters : sessionChapters;
    return filterChapters(raw, normalizedQuery);
  }, [source, projectChapters, sessionChapters, normalizedQuery]);

  const activeMarkdown = source === 'project' ? projectStoryMd : sessionStoryMd ?? '';

  useEffect(() => {
    if (highlightedId && storyEntries.some((e) => e.id === highlightedId)) {
      setSource('entries');
      return;
    }
    if (highlightedId && sessionChapters.some((c) => c.id === highlightedId)) {
      setSource('session');
      setSelectedId(highlightedId);
    }
  }, [highlightedId, storyEntries, sessionChapters]);

  useEffect(() => {
    if (source === 'entries') return;
    if (activeChapters.length === 0) {
      setSelectedId(null);
      return;
    }
    if (!selectedId || !activeChapters.some((c) => c.id === selectedId)) {
      setSelectedId(activeChapters[0].id);
    }
  }, [source, activeChapters, selectedId]);

  const selectedChapter =
    activeChapters.find((c) => c.id === selectedId) ?? activeChapters[0] ?? null;

  const pillClass = (tab: RiverSource) =>
    `inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-[11px] font-medium transition ${
      source === tab
        ? 'bg-violet-500/22 text-violet-100 ring-1 ring-violet-400/35'
        : 'text-slate-400 hover:bg-white/5 hover:text-slate-100'
    }`;

  return (
    <div className="flex h-full min-h-0 flex-col gap-4">
      {/* Source Switcher */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="inline-flex gap-1 rounded-full border border-white/10 bg-black/25 p-1">
          <button type="button" onClick={() => setSource('session')} className={pillClass('session')}>
            <FileText className="h-3 w-3" />
            <span>This Session</span>
            <span className="font-mono text-[10px] text-cyan-300/80">{sessionChapters.length}</span>
          </button>
          <button type="button" onClick={() => setSource('project')} className={pillClass('project')}>
            <BookOpen className="h-3 w-3" />
            <span>Project Story</span>
            <span className="font-mono text-[10px] text-violet-300/80">{projectChapters.length}</span>
          </button>
          <button type="button" onClick={() => setSource('entries')} className={pillClass('entries')}>
            <Layers className="h-3 w-3" />
            <span>Entries</span>
            <span className="font-mono text-[10px] text-slate-300/80">{storyEntries.length}</span>
          </button>
        </div>

        {source !== 'entries' && activeMarkdown.trim().length > 0 && (
          <div className="inline-flex rounded-full border border-white/10 bg-black/25 p-0.5 text-[10px]">
            <button
              type="button"
              onClick={() => setRawView(false)}
              className={`rounded-full px-2.5 py-0.5 transition ${
                !rawView ? 'bg-white/12 text-slate-100' : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              Rendered
            </button>
            <button
              type="button"
              onClick={() => setRawView(true)}
              className={`rounded-full px-2.5 py-0.5 transition ${
                rawView ? 'bg-white/12 text-slate-100' : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              Raw
            </button>
          </div>
        )}
      </div>

      {/* Entries tab */}
      {source === 'entries' && (
        <div className="min-h-0 flex-1 overflow-y-auto pr-1">
          {storyEntries.length === 0 ? (
            <div className="rounded-2xl border border-dashed border-violet-300/20 p-6 text-center text-xs text-slate-400">
              {normalizedQuery
                ? 'No memory entries match that filter.'
                : 'No workspace trail entries yet. Promote durable notes to Long-Term or prune noise.'}
            </div>
          ) : (
            <div className="space-y-3">{storyEntries.map(renderEntryCard)}</div>
          )}
        </div>
      )}

      {/* Split-pane Memory River timeline */}
      {source !== 'entries' && (
        <div className="grid min-h-0 flex-1 grid-cols-1 gap-4 md:grid-cols-[230px_1fr]">
          {/* Left column: glowing vertical timeline spine */}
          <div className="relative min-h-0 overflow-y-auto pr-1">
            {activeChapters.length === 0 ? (
              <div className="rounded-2xl border border-dashed border-violet-300/20 p-4 text-center text-[11px] text-slate-400">
                {source === 'session' && !activeConvId
                  ? 'Select a conversation to view its session story.'
                  : normalizedQuery
                    ? 'No chapters match that filter.'
                    : 'No chapters recorded yet.'}
              </div>
            ) : (
              <div className="relative pl-5">
                <div
                  aria-hidden="true"
                  className="absolute bottom-2 left-[7px] top-2 w-px bg-gradient-to-b from-cyan-400/55 via-violet-400/40 to-transparent"
                />
                <div className="space-y-1.5">
                  {activeChapters.map((ch, idx) => {
                    const isSelected = selectedChapter?.id === ch.id;
                    const draft = isDraftTitle(ch.title);
                    return (
                      <button
                        key={ch.id}
                        type="button"
                        onClick={() => {
                          setSelectedId(ch.id);
                          setRawView(false);
                        }}
                        className={`group relative flex w-full flex-col items-start rounded-2xl border px-3 py-2 text-left transition ${
                          isSelected
                            ? 'border-violet-400/40 bg-violet-500/14 text-slate-100'
                            : 'border-transparent bg-white/[0.02] text-slate-400 hover:border-white/10 hover:bg-white/[0.05] hover:text-slate-200'
                        }`}
                      >
                        <span
                          className={`absolute -left-[17px] top-3 h-2.5 w-2.5 rounded-full border border-[#0f1523] transition ${
                            draft
                              ? 'animate-pulse bg-amber-300 shadow-[0_0_8px_rgba(252,211,77,0.75)]'
                              : isSelected
                                ? 'bg-cyan-300 shadow-[0_0_10px_rgba(103,232,249,0.8)]'
                                : 'bg-violet-400/55 group-hover:bg-violet-300'
                          }`}
                        />
                        <span className="line-clamp-2 text-[11.5px] font-medium leading-snug">
                          {ch.title}
                        </span>
                        <span className="mt-1 flex items-center gap-1.5 font-mono text-[9.5px] text-slate-500">
                          {idx === 0 && <span className="text-cyan-300/85">latest</span>}
                          {draft && <span className="text-amber-300/85">DRAFT</span>}
                        </span>
                      </button>
                    );
                  })}
                </div>
              </div>
            )}
          </div>

          {/* Right column: calm chapter reading pane */}
          <div className="min-h-0 overflow-y-auto rounded-2xl border border-white/10 bg-[#0b101b]/75 p-4">
            {rawView ? (
              <pre className="whitespace-pre-wrap font-mono text-[11.5px] leading-relaxed text-slate-300">
                {activeMarkdown || 'No raw story recorded yet.'}
              </pre>
            ) : selectedChapter ? (
              <div className="space-y-3">
                <div className="border-b border-white/8 pb-2.5">
                  <div className="flex flex-wrap items-center gap-2">
                    <h3 className="text-sm font-semibold text-slate-100">{selectedChapter.title}</h3>
                    {isDraftTitle(selectedChapter.title) && (
                      <span className="rounded-full bg-amber-400/15 px-2 py-0.5 font-mono text-[9.5px] text-amber-200">
                        DRAFT
                      </span>
                    )}
                  </div>
                  <p className="mt-0.5 font-mono text-[10px] text-slate-500">
                    {source === 'project' ? 'myStory.md' : 'story.md'}
                  </p>
                </div>
                <MarkdownView
                  content={selectedChapter.body || '*Empty chapter*'}
                  className="text-[12.5px] leading-relaxed"
                />
              </div>
            ) : activeMarkdown.trim().length > 0 ? (
              <MarkdownView content={activeMarkdown} className="text-[12.5px] leading-relaxed" />
            ) : (
              <div className="flex h-full items-center justify-center text-center text-xs text-slate-500">
                {source === 'session'
                  ? 'No session story recorded yet. Append-only entries appear here as the agent works.'
                  : 'No project story recorded yet.'}
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
