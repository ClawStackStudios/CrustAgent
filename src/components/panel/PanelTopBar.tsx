import { useEffect, useMemo, useRef } from 'react';
import {
  ArrowLeftRight,
  Brain,
  FileDiff,
  FileText,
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
  activeClass: string;
  Icon: typeof LayoutList;
}> = [
  { mode: 'overview', label: 'Overview (Wave 4)', activeClass: 'bg-[#212835] text-sky-300', Icon: LayoutList },
  { mode: 'review', label: 'Review Git Diff (Wave 4)', activeClass: 'bg-[#212835] text-emerald-300', Icon: FileDiff },
  { mode: 'terminal', label: 'Terminal Stream (Wave 4)', activeClass: 'bg-[#212835] text-amber-300', Icon: Terminal },
  { mode: 'brain', label: 'Living Brain & Story', activeClass: 'bg-[#212835] text-violet-300', Icon: Brain },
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

  const tabsRef = useRef<HTMLDivElement | null>(null);
  useEffect(() => {
    const el = tabsRef.current;
    if (!el) return;
    const onWheel = (e: WheelEvent) => {
      const delta = Math.abs(e.deltaY) > Math.abs(e.deltaX) ? e.deltaY : e.deltaX;
      if (delta !== 0 && el.scrollWidth > el.clientWidth) {
        e.preventDefault();
        el.scrollLeft += delta;
      }
    };
    el.addEventListener('wheel', onWheel, { passive: false });
    return () => el.removeEventListener('wheel', onWheel);
  }, []);

  return (
    <div className="flex items-center gap-1.5 border-b border-[#262c36] bg-[#131820] px-2 py-1.5 select-none">
      {/* Top-left 4-icon mode strip */}
      <div className="flex shrink-0 items-center gap-0.5">
        {MODE_BUTTONS.map(({ mode: itemMode, label, activeClass, Icon }) => {
          const isActive = mode === itemMode;
          return (
            <button
              key={itemMode}
              type="button"
              onClick={() => setMode(itemMode)}
              title={label}
              aria-label={label}
              className={`rounded-md p-1.5 transition ${
                isActive ? activeClass : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
              }`}
            >
              <Icon className="h-3.5 w-3.5" />
            </button>
          );
        })}
      </div>

      {/* Vertical divider */}
      <div className="h-4 w-px shrink-0 bg-[#262c36]" />

      {/* Horizontal scrollable artifact tab bar */}
      <div ref={tabsRef} className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
        {openArtifacts.length > 0 ? (
          openArtifacts.map((a) => {
            const isActive = mode === 'artifact' && a.id === activeArtifactId;
            const tabTitle = a.title || a.filename;
            return (
              <div
                key={a.id}
                className={`group inline-flex max-w-[168px] shrink-0 items-center rounded-md text-[11px] font-medium transition ${
                  isActive
                    ? 'bg-[#212835] text-slate-100 ring-1 ring-[#303846]'
                    : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
                }`}
              >
                <button
                  type="button"
                  onClick={() => {
                    setMode('artifact');
                    if (activeConvId) void selectArtifact(activeConvId, a.id);
                  }}
                  title={`${tabTitle} (${a.filename})`}
                  className="inline-flex min-w-0 flex-1 items-center gap-1.5 py-1 pl-2 pr-1 text-left"
                >
                  <FileText className="h-3 w-3 shrink-0 text-sky-400/80" />
                  <span className="truncate">{tabTitle}</span>
                </button>
                <button
                  type="button"
                  onClick={() => {
                    if (activeConvId) closeArtifactTab(activeConvId, a.id);
                  }}
                  title={`Close ${tabTitle}`}
                  aria-label={`Close ${tabTitle}`}
                  className={`mr-1 rounded p-0.5 text-slate-500 transition hover:bg-[#2a3342] hover:text-slate-100 ${
                    isActive ? 'opacity-80' : 'opacity-0 group-hover:opacity-100 focus:opacity-100'
                  }`}
                >
                  <X className="h-2.5 w-2.5" />
                </button>
              </div>
            );
          })
        ) : (
          <span className="px-1.5 text-[11px] text-slate-500">Artifacts</span>
        )}
      </div>

      {/* Top-right panel controls: Swap Side, Expand, Close */}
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
          className="rounded-md p-1.5 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
        >
          <ArrowLeftRight className="h-3.5 w-3.5" />
        </button>

        <button
          type="button"
          onClick={togglePanelExpanded}
          title={panelExpanded ? 'Restore panel width' : 'Expand panel width'}
          aria-label={panelExpanded ? 'Restore panel width' : 'Expand panel width'}
          className="rounded-md p-1.5 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
        >
          {panelExpanded ? <Minimize2 className="h-3.5 w-3.5" /> : <Maximize2 className="h-3.5 w-3.5" />}
        </button>

        <button
          type="button"
          onClick={() => setRightPanelOpen(false)}
          title="Close workbench panel"
          aria-label="Close workbench panel"
          className="rounded-md p-1.5 text-slate-400 transition hover:bg-[#212835] hover:text-slate-100"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>
    </div>
  );
}
