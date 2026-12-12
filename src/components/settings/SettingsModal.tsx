import { FolderLock, KeyRound, Layers, Shield, Sparkles } from 'lucide-react';
import { useSettingsStore, type SettingsTab } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { ModalShell } from '../shared/ModalShell';
import { AllowedDirsEditor } from './AllowedDirsEditor';
import { CustomizationsTab } from './CustomizationsTab';
import { NudgesTab } from './NudgesTab';
import { OpenRouterTab } from './OpenRouterTab';
import { PermissionsTab } from './PermissionsTab';

const TABS: { id: SettingsTab; label: string; icon: typeof KeyRound }[] = [
  { id: 'openrouter', label: 'OpenRouter & Models', icon: KeyRound },
  { id: 'permissions', label: 'Permissions & Safety', icon: Shield },
  { id: 'external', label: 'External Directories', icon: FolderLock },
  { id: 'nudges', label: 'Custom Nudges', icon: Sparkles },
  { id: 'customizations' as SettingsTab, label: 'Customizations', icon: Layers },
];

export function SettingsModal() {
  const { modalOpen, activeTab, closeModal, setActiveTab } = useSettingsStore();
  const { workspaces, activeWorkspaceId, hydrateWorkspaces } = useWorkbenchStore();
  const activeWs = workspaces.find((w) => w.id === activeWorkspaceId) ?? null;

  return (
    <ModalShell open={modalOpen} title="Settings" onClose={closeModal} maxWidthClass="max-w-4xl">
      <div className="flex min-h-[460px] flex-col sm:flex-row">
        <nav className="w-full shrink-0 border-b border-[#262c36] bg-[#131820] p-2.5 sm:w-52 sm:border-b-0 sm:border-r">
          <div className="space-y-1">
            {TABS.map((t) => {
              const Icon = t.icon;
              const active = activeTab === t.id;
              return (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => setActiveTab(t.id)}
                  className={`flex w-full items-center gap-2 rounded-lg px-3 py-2 text-left text-xs font-medium transition ${
                    active
                      ? 'bg-[#212835] text-slate-100'
                      : 'text-slate-400 hover:bg-[#1a202b] hover:text-slate-200'
                  }`}
                >
                  <Icon className="h-3.5 w-3.5" />
                  <span>{t.label}</span>
                </button>
              );
            })}
          </div>
        </nav>

        <div className="min-w-0 flex-1 p-5">
          {activeTab === 'openrouter' && <OpenRouterTab />}
          {activeTab === 'permissions' && <PermissionsTab />}
          {activeTab === 'external' &&
            (activeWs ? (
              <AllowedDirsEditor
                workspaceId={activeWs.id}
                workspaceName={activeWs.name}
                onModeChanged={() => void hydrateWorkspaces()}
              />
            ) : (
              <div className="rounded-lg border border-dashed border-[#262c36] p-6 text-center text-xs text-slate-400">
                Add and select a workspace in the Left Sidebar to manage its allowed external
                directories and saved prefix rules.
              </div>
            ))}
          {activeTab === 'nudges' && <NudgesTab />}
          {(activeTab as string) === 'customizations' && <CustomizationsTab />}
        </div>
      </div>
    </ModalShell>
  );
}
