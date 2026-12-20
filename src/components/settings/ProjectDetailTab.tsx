import { useEffect, useState } from 'react';
import { Folder, Globe, Shield, Terminal, Trash2 } from 'lucide-react';
import { ipc } from '../../lib/ipc';
import type { PermissionMode } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { AllowedDirsEditor } from './AllowedDirsEditor';

interface TokenBudget {
  rulesTokens: number;
  skillsCount: number;
  workflowsCount: number;
  pluginsCount: number;
}

export function ProjectDetailTab({ workspaceId }: { workspaceId: string }) {
  const { workspaces, conversationsByWorkspace, hydrateWorkspaces, removeWorkspace } =
    useWorkbenchStore();
  const { setActiveTab } = useSettingsStore();
  const ws = workspaces.find((w) => w.id === workspaceId) ?? null;

  const [budget, setBudget] = useState<TokenBudget>({
    rulesTokens: 0,
    skillsCount: 0,
    workflowsCount: 0,
    pluginsCount: 0,
  });
  const [confirmDelete, setConfirmDelete] = useState(false);

  useEffect(() => {
    setConfirmDelete(false);
    void ipc
      .listCustomizationsOverview(workspaceId)
      .then((res) => {
        const rulesTokens = res.rules
          .filter((r) => !r.demoted)
          .reduce((acc, r) => acc + (r.estimated_tokens ?? 0), 0);
        setBudget({
          rulesTokens,
          skillsCount: res.skills.length,
          workflowsCount: res.workflows.length,
          pluginsCount: res.plugins.length,
        });
      })
      .catch(() => {});
  }, [workspaceId]);

  if (!ws) {
    return (
      <div className="rounded-lg border border-dashed border-[#262c36] p-6 text-center text-xs text-slate-400">
        Project not found. Select another project from the sidebar.
      </div>
    );
  }

  const convCount = (conversationsByWorkspace[ws.id] ?? []).length;
  const budgetPct = Math.min(100, Math.round((budget.rulesTokens / 16_000) * 100));

  const handlePresetChange = async (val: string) => {
    const mode = val === 'inherit' ? null : (val as PermissionMode);
    await ipc.updateWorkspacePermissionMode(ws.id, mode);
    await hydrateWorkspaces();
  };

  const handleDeleteProject = async () => {
    await removeWorkspace(ws.id);
    setConfirmDelete(false);
    setActiveTab('general');
  };

  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-base font-semibold text-slate-100">{ws.name}</h3>
        <p className="mt-0.5 text-xs text-slate-400">
          Manage project folders, permissions, customizations, and lifecycle.
        </p>
      </div>

      {/* Folders */}
      <section className="space-y-2">
        <h4 className="text-xs font-semibold text-slate-200">Folders</h4>
        <div className="rounded-xl border border-[#262c36] bg-[#0d1117] p-3.5 space-y-3">
          <div className="flex items-center gap-2 rounded-lg border border-[#262c36] bg-[#161b22] px-3 py-2 text-xs text-slate-200">
            <Folder className="h-3.5 w-3.5 shrink-0 text-sky-400" />
            <span className="truncate font-mono">{ws.root_path}</span>
          </div>
          <AllowedDirsEditor
            workspaceId={ws.id}
            workspaceName={ws.name}
            onModeChanged={() => void hydrateWorkspaces()}
          />
        </div>
      </section>

      {/* Permission Settings */}
      <section className="space-y-2">
        <div>
          <h4 className="text-xs font-semibold text-slate-200">Permission Settings</h4>
          <p className="text-[11px] text-slate-400">
            Also includes Global Permissions when working in this project.
          </p>
        </div>
        <div className="divide-y divide-[#262c36] rounded-xl border border-[#262c36] bg-[#0d1117]">
          <div className="flex items-center justify-between gap-4 px-4 py-3">
            <div>
              <div className="text-xs font-medium text-slate-200">Permission Preset</div>
              <div className="text-[11px] text-slate-400">
                Override global preset for {ws.name}.
              </div>
            </div>
            <select
              value={ws.permission_mode_override ?? 'inherit'}
              onChange={(e) => void handlePresetChange(e.target.value)}
              className="rounded-lg border border-[#303846] bg-[#161b22] px-3 py-1.5 text-xs text-slate-100"
            >
              <option value="inherit">Inherit Global</option>
              <option value="request_review">Request Review</option>
              <option value="secure">Default</option>
              <option value="turbo">Turbo</option>
            </select>
          </div>

          <div className="flex items-center justify-between gap-4 px-4 py-2.5">
            <div className="flex items-center gap-2 text-xs text-slate-300">
              <Shield className="h-3.5 w-3.5 text-slate-400" />
              <span>File Access &amp; Classifier Rules</span>
            </div>
            <button
              type="button"
              onClick={() => setActiveTab('permissions')}
              className="rounded-lg border border-[#303846] bg-[#161b22] px-3 py-1 text-xs text-slate-200 hover:bg-[#212835]"
            >
              Open
            </button>
          </div>

          <div className="flex items-center justify-between gap-4 px-4 py-2.5">
            <div className="flex items-center gap-2 text-xs text-slate-300">
              <Globe className="h-3.5 w-3.5 text-slate-400" />
              <span>Network Access Rules</span>
            </div>
            <button
              type="button"
              onClick={() => setActiveTab('permissions')}
              className="rounded-lg border border-[#303846] bg-[#161b22] px-3 py-1 text-xs text-slate-200 hover:bg-[#212835]"
            >
              Open
            </button>
          </div>

          <div className="flex items-center justify-between gap-4 px-4 py-2.5">
            <div className="flex items-center gap-2 text-xs text-slate-300">
              <Terminal className="h-3.5 w-3.5 text-slate-400" />
              <span>Terminal Commands &amp; Hooks</span>
            </div>
            <button
              type="button"
              onClick={() => setActiveTab('customizations')}
              className="rounded-lg border border-[#303846] bg-[#161b22] px-3 py-1 text-xs text-slate-200 hover:bg-[#212835]"
            >
              Open
            </button>
          </div>
        </div>
      </section>

      {/* Customizations Budget */}
      <section className="space-y-2">
        <div className="flex items-center justify-between">
          <h4 className="text-xs font-semibold text-slate-200">Customizations</h4>
          <button
            type="button"
            onClick={() => setActiveTab('customizations')}
            className="text-[11px] text-sky-400 hover:text-sky-300"
          >
            Inspect All →
          </button>
        </div>
        <div className="rounded-xl border border-[#262c36] bg-[#0d1117] p-3.5 space-y-2">
          <div className="text-[11px] text-slate-400">
            {Math.max(0, 100 - budgetPct)}% of rules token budget available ({budget.rulesTokens.toLocaleString()} / 16,000 tokens).
          </div>
          <div className="h-1.5 w-full overflow-hidden rounded-full bg-[#1a202b]">
            <div className="h-full bg-sky-400 transition-all" style={{ width: `${budgetPct}%` }} />
          </div>
          <div className="flex flex-wrap gap-4 pt-1 text-[11px] text-slate-300">
            <span>Skills: {budget.skillsCount}</span>
            <span>Workflows: {budget.workflowsCount}</span>
            <span>Plugins: {budget.pluginsCount}</span>
          </div>
        </div>
      </section>

      {/* Danger Zone */}
      <section className="space-y-2">
        <h4 className="text-xs font-semibold text-rose-300">Danger Zone</h4>
        <div className="flex items-center justify-between gap-4 rounded-xl border border-rose-500/30 bg-rose-500/5 px-4 py-3">
          <div>
            <div className="text-xs font-medium text-slate-200">Delete Project</div>
            <div className="text-[11px] text-slate-400">
              Remove <strong>{ws.name}</strong> from CrustAgent ({convCount} conversation{convCount === 1 ? '' : 's'}).
            </div>
          </div>
          {confirmDelete ? (
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() => void handleDeleteProject()}
                className="rounded-lg bg-rose-500 px-3 py-1.5 text-xs font-semibold text-white hover:bg-rose-400"
              >
                Confirm Delete
              </button>
              <button
                type="button"
                onClick={() => setConfirmDelete(false)}
                className="rounded-lg border border-[#303846] px-2.5 py-1.5 text-xs text-slate-300"
              >
                Cancel
              </button>
            </div>
          ) : (
            <button
              type="button"
              onClick={() => setConfirmDelete(true)}
              className="inline-flex items-center gap-1.5 rounded-lg bg-rose-500/20 px-3 py-1.5 text-xs font-medium text-rose-200 ring-1 ring-rose-400/40 hover:bg-rose-500/30"
            >
              <Trash2 className="h-3.5 w-3.5" />
              Delete Project
            </button>
          )}
        </div>
      </section>
    </div>
  );
}
