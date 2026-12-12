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
  const fallbackArtifacts = useBrainPanelStore((s) => s.artifacts);
  const fallbackSelectedId = useBrainPanelStore((s) => s.selectedArtifactId);
  const setMode = useBrainPanelStore((s) => s.setMode);
  const selectArtifact = useBrainPanelStore((s) => s.selectArtifact);
  const togglePanelSide = useBrainPanelStore((s) => s.togglePanelSide);
  const togglePanelExpanded = useBrainPanelStore((s) => s.togglePanelExpanded);

  const artifacts = activeConvId ? artifactsByConv[activeConvId] ?? fallbackArtifacts : fallbackArtifacts;
  const activeArtifactId = activeConvId
    ? activeArtifactByConv[activeConvId] ?? fallbackSelectedId
    : fallbackSelectedId;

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
      <div className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
        {artifacts.length > 0 ? (
          artifacts.map((a) => {
            const isActive = mode === 'artifact' && a.id === activeArtifactId;
            const tabTitle = a.title || a.filename;
            return (
              <button
                key={a.id}
                type="button"
                onClick={() => {
                  setMode('artifact');
                  if (activeConvId) void selectArtifact(activeConvId, a.id);
                }}
                title={`${tabTitle} (${a.filename})`}
                className={`inline-flex max-w-[148px] shrink-0 items-center gap-1.5 rounded-md px-2 py-1 text-[11px] font-medium transition ${
                  isActive
                    ? 'bg-[#212835] text-slate-100 ring-1 ring-[#303846]'
                    : 'text-slate-400 hover:bg-[#191f2a] hover:text-slate-200'
                }`}
              >
                <FileText className="h-3 w-3 shrink-0 text-sky-400/80" />
                <span className="truncate">{tabTitle}</span>
              </button>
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
