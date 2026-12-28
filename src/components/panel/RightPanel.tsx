import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { ArtifactViewer } from './ArtifactViewer';
import { BrainInspector } from './BrainInspector';
import { OverviewView } from './OverviewView';
import { PanelTopBar } from './PanelTopBar';
import { ReviewView } from './ReviewView';
import { TerminalView } from './TerminalView';
import { WorkspaceFilesView } from './WorkspaceFilesView';

export function RightPanel() {
  const mode = useBrainPanelStore((s) => s.mode);
  const panelSide = useBrainPanelStore((s) => s.panelSide);
  const sidePadding = panelSide === 'right' ? 'pl-1.5 pr-2' : 'pl-2 pr-1.5';

  return (
    <aside className={`h-full bg-[#0d1117] py-2 ${sidePadding}`}>
      <div className="flex h-full flex-col overflow-hidden rounded-2xl border border-[#2a3240]/90 bg-[#121721] shadow-[0_12px_32px_rgba(0,0,0,0.45)]">
        <PanelTopBar />
        <div className="min-h-0 flex-1">
          {mode === 'artifact' && <ArtifactViewer />}
          {mode === 'overview' && <OverviewView />}
          {mode === 'review' && <ReviewView />}
          {mode === 'files' && <WorkspaceFilesView />}
          {mode === 'terminal' && <TerminalView />}
          {mode === 'brain' && <BrainInspector />}
        </div>
      </div>
    </aside>
  );
}
