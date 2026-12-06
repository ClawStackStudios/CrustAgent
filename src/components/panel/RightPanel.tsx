import { X } from 'lucide-react';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { ArtifactViewer } from './ArtifactViewer';
import { BrainInspector } from './BrainInspector';

export function RightPanel() {
  const { activeTab, setActiveTab, artifacts } = useBrainPanelStore();
  const setRightPanelOpen = useWorkbenchStore((s) => s.setRightPanelOpen);

  return (
    <aside className="flex h-full flex-col border-l border-[#262c36] bg-[#131820]">
      <div className="flex items-center justify-between border-b border-[#262c36] px-2">
        <div className="flex flex-1">
          <button
            type="button"
            onClick={() => setActiveTab('artifacts')}
            className={`flex-1 border-b-2 px-3 py-2.5 text-xs font-semibold transition ${
              activeTab === 'artifacts'
                ? 'border-sky-400 text-sky-300'
                : 'border-transparent text-slate-400 hover:text-slate-200'
            }`}
          >
            Artifacts{artifacts.length > 0 ? ` (${artifacts.length})` : ''}
          </button>
          <button
            type="button"
            onClick={() => setActiveTab('brain')}
            className={`flex-1 border-b-2 px-3 py-2.5 text-xs font-semibold transition ${
              activeTab === 'brain'
                ? 'border-violet-400 text-violet-300'
                : 'border-transparent text-slate-400 hover:text-slate-200'
            }`}
          >
            Brain
          </button>
        </div>

        <button
          type="button"
          onClick={() => setRightPanelOpen(false)}
          className="ml-1 rounded-md p-1 text-slate-400 hover:bg-[#212835] hover:text-slate-100"
          title="Close right panel"
        >
          <X className="h-3.5 w-3.5" />
        </button>
      </div>

      <div className="min-h-0 flex-1">
        {activeTab === 'artifacts' ? <ArtifactViewer /> : <BrainInspector />}
      </div>
    </aside>
  );
}
