import { Trash2 } from 'lucide-react';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { AllowedDirsEditor } from '../settings/AllowedDirsEditor';
import { ModalShell } from '../shared/ModalShell';

export function ProjectSettingsModal() {
  const {
    workspaces,
    activeWorkspaceId,
    projectSettingsOpen,
    setProjectSettingsOpen,
    hydrateWorkspaces,
    removeWorkspace,
  } = useWorkbenchStore();

  const activeWs = workspaces.find((w) => w.id === activeWorkspaceId) ?? null;

  return (
    <ModalShell
      open={projectSettingsOpen && Boolean(activeWs)}
      title={activeWs ? `Workspace Settings — ${activeWs.name}` : 'Workspace Settings'}
      onClose={() => setProjectSettingsOpen(false)}
      maxWidthClass="max-w-xl"
    >
      {activeWs && (
        <div className="space-y-6 p-5">
          <div className="rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-2">
            <div className="text-[11px] text-slate-400">Canonical Workspace Root</div>
            <div className="mt-0.5 truncate font-mono text-xs text-slate-200">
              {activeWs.root_path}
            </div>
          </div>

          <AllowedDirsEditor
            workspaceId={activeWs.id}
            workspaceName={activeWs.name}
            onModeChanged={() => void hydrateWorkspaces()}
          />

          <div className="border-t border-[#262c36] pt-4">
            <button
              type="button"
              onClick={async () => {
                await removeWorkspace(activeWs.id);
                setProjectSettingsOpen(false);
              }}
              className="inline-flex items-center gap-1.5 rounded-lg border border-red-500/30 bg-red-500/10 px-3 py-1.5 text-xs font-medium text-red-300 hover:bg-red-500/20"
            >
              <Trash2 className="h-3.5 w-3.5" />
              Remove Workspace from CrustAgent
            </button>
            <p className="mt-1 text-[11px] text-slate-500">
              Removes project history and Tier 1 story from ~/.crustagent/brain (preserves Global
              Promoted memories and never deletes your repository files).
            </p>
          </div>
        </div>
      )}
    </ModalShell>
  );
}
