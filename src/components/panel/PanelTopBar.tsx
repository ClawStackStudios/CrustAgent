import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  ArrowLeftRight,
  Brain,
  FileDiff,
  FileText,
  FolderOpen,
  LayoutList,
  Maximize2,
  Minimize2,
  Terminal,
  X,
} from 'lucide-react';
import { type RightPanelMode, useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

const EMPTY_CLOSED: string[] = [];

const MODE_BUTTONS: Array<{
  mode: Exclude<RightPanelMode, 'artifact'>;
  label: string;
  shortLabel: string;
  activePillClass: string;
  activeIconClass: string;
  Icon: typeof LayoutList;
}> = [
  {
    mode: 'overview',
    label: 'Overview',
    shortLabel: 'Overview',
    activePillClass: 'bg-[#1f2838] text-slate-100 ring-1 ring-sky-400/25',
    activeIconClass: 'text-sky-300',
    Icon: LayoutList,
  },
  {
    mode: 'review',
    label: 'Review Git Diff',
    shortLabel: 'Review',
    activePillClass: 'bg-[#1f2838] text-slate-100 ring-1 ring-emerald-400/25',
    activeIconClass: 'text-emerald-300',
    Icon: FileDiff,
  },
  {
    mode: 'files',
    label: 'Workspace Files',
    shortLabel: 'Files',
    activePillClass: 'bg-[#1f2838] text-slate-100 ring-1 ring-cyan-400/25',
    activeIconClass: 'text-cyan-300',
    Icon: FolderOpen,
  },
  {
    mode: 'terminal',
    label: 'Terminal Stream',
    shortLabel: 'Terminal',
    activePillClass: 'bg-[#1f2838] text-slate-100 ring-1 ring-amber-400/25',
    activeIconClass: 'text-amber-300',
    Icon: Terminal,
  },
  {
    mode: 'brain',
    label: 'Living Brain & Story',
    shortLabel: 'Brain',
    activePillClass: 'bg-[#1f2838] text-slate-100 ring-1 ring-violet-400/25',
    activeIconClass: 'text-violet-300',
    Icon: Brain,
  },
];

export function PanelTopBar() {
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const setRightPanelOpen = useWorkbenchStore((s) => s.setRightPanelOpen);

  const mode = useBrainPanelStore((s) => s.mode);
  const panelSide = useBrainPanelStore((s) => s.panelSide);
  const panelExpanded = useBrainPanelStore((s) => s.panelExpanded);
  const artifactsByConv = useBrainPanelStore((s) => s.artifactsByConv);
  const activeArtifactByConv = useBrainPanelStore((s) => s.activeArtifactByConv);
  const closedArtifactTabsByConv = useBrainPanelStore((s) => s.closedArtifactTabsByConv);
  const fallbackArtifacts = useBrainPanelStore((s) => s.artifacts);
  const fallbackSelectedId = useBrainPanelStore((s) => s.selectedArtifactId);
  const setMode = useBrainPanelStore((s) => s.setMode);
  const selectArtifact = useBrainPanelStore((s) => s.selectArtifact);
  const closeArtifactTab = useBrainPanelStore((s) => s.closeArtifactTab);
  const togglePanelSide = useBrainPanelStore((s) => s.togglePanelSide);
  const togglePanelExpanded = useBrainPanelStore((s) => s.togglePanelExpanded);

  const artifacts = activeConvId ? artifactsByConv[activeConvId] ?? fallbackArtifacts : fallbackArtifacts;
  const closedIds = (activeConvId ? closedArtifactTabsByConv[activeConvId] : undefined) ?? EMPTY_CLOSED;
  const openArtifacts = useMemo(
    () => artifacts.filter((a) => !closedIds.includes(a.id)),
    [artifacts, closedIds],
  );
  const activeArtifactId = activeConvId
    ? activeArtifactByConv[activeConvId] ?? fallbackSelectedId
    : fallbackSelectedId;

  const hasOpenArtifacts = openArtifacts.length > 0;
  const tabsRef = useRef<HTMLDivElement | null>(null);
  const [scrollEdges, setScrollEdges] = useState({ left: false, right: false });

  const updateScrollEdges = useCallback(() => {
    const el = tabsRef.current;
    if (!el) {
      setScrollEdges({ left: false, right: false });
      return;
    }
    const left = el.scrollLeft > 2;
    const right = el.scrollLeft + el.clientWidth < el.scrollWidth - 2;
    setScrollEdges((prev) => (prev.left === left && prev.right === right ? prev : { left, right }));
  }, []);

  useEffect(() => {
    const el = tabsRef.current;
    if (!el) return;
    updateScrollEdges();
    const onWheel = (e: WheelEvent) => {
      const delta = Math.abs(e.deltaY) > Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
      if (delta !== 0 && el.scrollWidth > el.clientWidth) {
        e.preventDefault();
        el.scrollLeft += delta;
      }
    };
    el.addEventListener('wheel', onWheel, { passive: false });
    el.addEventListener('scroll', updateScrollEdges, { passive: true });
    window.addEventListener('resize', updateScrollEdges);
    return () => {
      el.removeEventListener('wheel', onWheel);
      el.removeEventListener('scroll', updateScrollEdges);
      window.removeEventListener('resize', updateScrollEdges);
    };
  }, [hasOpenArtifacts, openArtifacts.length, updateScrollEdges]);

  return (
    <header className="flex shrink-0 flex-col border-b border-[#1e2633] bg-[#121721] select-none">
      {/* Row 1: 48px shared header rhythm with expanding segmented pill switcher */}
      <div className="flex h-12 items-center justify-between gap-2 px-2.5">
        <div className="flex shrink-0 items-center gap-0.5 rounded-xl bg-[#0b0f16] p-0.5 ring-1 ring-[#232b38]">
          {MODE_BUTTONS.map(
            ({ mode: itemMode, label, shortLabel, activePillClass, activeIconClass, Icon }) => {
              const isActive = mode === itemMode;
              return (
                <button
                  key={itemMode}
                  type="button"
                  onClick={() => setMode(itemMode)}
                  title={label}
                  aria-label={label}
                  className={`inline-flex items-center gap-1.5 rounded-[10px] py-1.5 text-[11px] font-medium transition ${
                    isActive
                      ? `${activePillClass} px-2.5 shadow-sm`
                      : 'px-2 text-slate-400 hover:bg-[#161c27] hover:text-slate-200'
                  }`}
                >
                  <Icon className={`h-3.5 w-3.5 shrink-0 ${isActive ? activeIconClass : ''}`} />
                  {isActive && <span className="leading-none">{shortLabel}</span>}
                </button>
              );
            },
          )}
        </div>

        {/* Right-aligned panel controls: Swap Side, Expand, Close */}
        <div className="flex shrink-0 items-center gap-0.5">
          <button
            type="button"
            onClick={togglePanelSide}
            title={
              panelSide === 'right'
                ? 'Swap panel side: move left of chat'
                : 'Swap panel side: move right of chat'
            }
            aria-label="Swap panel side"
            className="rounded-lg p-1.5 text-slate-400 transition hover:bg-[#1f2838]/70 hover:text-slate-100"
          >
            <ArrowLeftRight className="h-3.5 w-3.5" />
          </button>

          <button
            type="button"
            onClick={togglePanelExpanded}
            title={panelExpanded ? 'Restore panel width' : 'Expand panel width'}
            aria-label={panelExpanded ? 'Restore panel width' : 'Expand panel width'}
            className="rounded-lg p-1.5 text-slate-400 transition hover:bg-[#1f2838]/70 hover:text-slate-100"
          >
            {panelExpanded ? (
              <Minimize2 className="h-3.5 w-3.5" />
            ) : (
              <Maximize2 className="h-3.5 w-3.5" />
            )}
          </button>

          <button
            type="button"
            onClick={() => setRightPanelOpen(false)}
            title="Close workbench panel"
            aria-label="Close workbench panel"
            className="rounded-lg p-1.5 text-slate-400 transition hover:bg-[#1f2838]/70 hover:text-slate-100"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {/* Row 2: Underline artifact tab strip with 30px edge fade masks & zero-shift dividers */}
      {hasOpenArtifacts && (
        <div className="relative border-t border-[#1e2633] bg-[#0f141d]/70">
          {scrollEdges.left && (
            <div className="pointer-events-none absolute inset-y-0 left-0 z-10 w-[30px] bg-gradient-to-r from-[#0f141d] to-transparent" />
          )}
          {scrollEdges.right && (
            <div className="pointer-events-none absolute inset-y-0 right-0 z-10 w-[30px] bg-gradient-to-l from-[#0f141d] to-transparent" />
          )}
          <div
            ref={tabsRef}
            className="flex min-w-0 items-center overflow-x-auto px-2.5 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
          >
            {openArtifacts.map((a, idx) => {
              const isActive = mode === 'artifact' && a.id === activeArtifactId;
              const nextIsActive =
                idx + 1 < openArtifacts.length &&
                mode === 'artifact' &&
                openArtifacts[idx + 1].id === activeArtifactId;
              const showDivider = idx + 1 < openArtifacts.length && !isActive && !nextIsActive;
              const tabTitle = a.title || a.filename;
              return (
                <div key={a.id} className="inline-flex shrink-0 items-center">
                  <div
                    className={`group inline-flex max-w-[180px] min-w-[63px] shrink-0 items-center border-b-2 text-[11px] font-medium transition ${
                      isActive
                        ? 'border-sky-400 text-slate-100'
                        : 'border-transparent text-slate-400 hover:border-[#334155] hover:text-slate-200'
                    }`}
                  >
                    <button
                      type="button"
                      onClick={() => {
                        setMode('artifact');
                        if (activeConvId) void selectArtifact(activeConvId, a.id);
                      }}
                      title={`${tabTitle} (${a.filename})`}
                      className="inline-flex min-w-0 flex-1 items-center gap-1.5 py-1.5 pl-1.5 pr-1 text-left"
                    >
                      <FileText
                        className={`h-3 w-3 shrink-0 ${
                          isActive ? 'text-sky-400' : 'text-slate-500 group-hover:text-sky-400/80'
                        }`}
                      />
                      <span className="truncate">{tabTitle}</span>
                    </button>
                    <button
                      type="button"
                      onClick={() => {
                        if (activeConvId) closeArtifactTab(activeConvId, a.id);
                      }}
                      title={`Close ${tabTitle}`}
                      aria-label={`Close ${tabTitle}`}
                      className={`mr-1 rounded p-0.5 text-slate-500 transition hover:bg-[#1f2838] hover:text-slate-100 ${
                        isActive ? 'opacity-80' : 'opacity-0 group-hover:opacity-100 focus:opacity-100'
                      }`}
                    >
                      <X className="h-2.5 w-2.5" />
                    </button>
                  </div>
                  {idx + 1 < openArtifacts.length && (
                    <span
                      aria-hidden="true"
                      className={`mx-0.5 h-3 w-px shrink-0 bg-[#2a3446] transition-opacity ${
                        showDivider ? 'opacity-100' : 'opacity-0'
                      }`}
                    />
                  )}
                </div>
              );
            })}
          </div>
        </div>
      )}
    </header>
  );
}
