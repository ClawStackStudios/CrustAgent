import { FileDiff, LayoutList, Terminal } from 'lucide-react';
import { type RightPanelMode, useBrainPanelStore } from '../../state/useBrainPanelStore';
import { ArtifactViewer } from './ArtifactViewer';
import { BrainInspector } from './BrainInspector';
import { PanelTopBar } from './PanelTopBar';

type PlaceholderMode = Extract<RightPanelMode, 'overview' | 'review' | 'terminal'>;

const PLACEHOLDER_META: Record<
  PlaceholderMode,
  { title: string; subtitle: string; badge: string; accent: string; Icon: typeof LayoutList }
> = {
  overview: {
    title: 'Session Overview',
    subtitle:
      'Active /goal & task_list.md progress, session/plan lock status, token budget gauge, and session story.md preview will render here.',
    badge: 'Wave 4 · OverviewView',
    accent: 'border-sky-500/25 bg-sky-500/5 text-sky-300',
    Icon: LayoutList,
  },
  review: {
    title: 'Workspace Git Review',
    subtitle:
      'Safe read-only git status and unified diff hunks for modified workspace files will render here.',
    badge: 'Wave 4 · ReviewView',
    accent: 'border-emerald-500/25 bg-emerald-500/5 text-emerald-300',
    Icon: FileDiff,
  },
  terminal: {
    title: 'Session Terminal Stream',
    subtitle:
      'Live run_command stdout/stderr streams, command history, and one-click kill/copy controls will render here.',
    badge: 'Wave 4 · TerminalView',
    accent: 'border-amber-500/25 bg-amber-500/5 text-amber-300',
    Icon: Terminal,
  },
};

function Wave4Placeholder({ mode }: { mode: PlaceholderMode }) {
  const { title, subtitle, badge, accent, Icon } = PLACEHOLDER_META[mode];
  return (
    <div className="flex h-full items-center justify-center p-6">
      <div className={`max-w-sm rounded-xl border p-5 text-center ${accent}`}>
        <div className="mx-auto mb-3 flex h-10 w-10 items-center justify-center rounded-lg bg-[#0d1117]/70">
          <Icon className="h-5 w-5" />
        </div>
        <div className="mb-1.5 inline-flex rounded-full border border-current/25 px-2 py-0.5 font-mono text-[10px] uppercase tracking-wider">
          {badge}
        </div>
        <h3 className="text-sm font-semibold text-slate-100">{title}</h3>
        <p className="mt-1.5 text-xs leading-relaxed text-slate-400">{subtitle}</p>
      </div>
    </div>
  );
}

export function RightPanel() {
  const mode = useBrainPanelStore((s) => s.mode);
  const panelSide = useBrainPanelStore((s) => s.panelSide);
  const borderEdge = panelSide === 'right' ? 'border-l' : 'border-r';

  return (
    <aside className={`flex h-full flex-col ${borderEdge} border-[#262c36] bg-[#131820]`}>
      <PanelTopBar />
      <div className="min-h-0 flex-1">
        {mode === 'artifact' && <ArtifactViewer />}
        {mode === 'brain' && <BrainInspector />}
        {(mode === 'overview' || mode === 'review' || mode === 'terminal') && (
          <Wave4Placeholder mode={mode} />
        )}
      </div>
    </aside>
  );
}
