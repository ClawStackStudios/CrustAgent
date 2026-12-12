import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { ArtifactViewer } from './ArtifactViewer';
import { BrainInspector } from './BrainInspector';
import { OverviewView } from './OverviewView';
import { PanelTopBar } from './PanelTopBar';
import { ReviewView } from './ReviewView';
import { TerminalView } from './TerminalView';

export function RightPanel() {
  const mode = useBrainPanelStore((s) => s.mode);
  const panelSide = useBrainPanelStore((s) => s.panelSide);
  const borderEdge = panelSide === 'right' ? 'border-l' : 'border-r';

  return (
    <aside className={`flex h-full flex-col ${borderEdge} border-[#262c36] bg-[#131820]`}>
      <PanelTopBar />
      <div className="min-h-0 flex-1">
        {mode === 'artifact' && <ArtifactViewer />}
        {mode === 'overview' && <OverviewView />}
        {mode === 'review' && <ReviewView />}
        {mode === 'terminal' && <TerminalView />}
        {mode === 'brain' && <BrainInspector />}
      </div>
    </aside>
  );
}
