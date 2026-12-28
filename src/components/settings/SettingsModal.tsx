import { Folder, FolderLock, Info, KeyRound, Layers, Moon, Shield, Sliders, Sparkles, User } from 'lucide-react';
import { useSettingsStore, type SettingsTab } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { ModalShell } from '../shared/ModalShell';
import { AboutHarnessTab } from './AboutHarnessTab';
import { AllowedDirsEditor } from './AllowedDirsEditor';
import { BackgroundAgentTab } from './BackgroundAgentTab';
import { CustomizationsTab } from './CustomizationsTab';
import { GeneralSettingsTab } from './GeneralSettingsTab';
import { IdentityProfileTab } from './IdentityProfileTab';
import { NudgesTab } from './NudgesTab';
import { OpenRouterTab } from './OpenRouterTab';
import { PermissionsTab } from './PermissionsTab';
import { ProjectDetailTab } from './ProjectDetailTab';

const TABS: { id: SettingsTab; label: string; icon: typeof KeyRound }[] = [
  { id: 'general', label: 'General', icon: Sliders },
  { id: 'identity', label: 'Identity & Profile', icon: User },
  { id: 'openrouter', label: 'OpenRouter & Models', icon: KeyRound },
  { id: 'permissions', label: 'Permissions & Rules', icon: Shield },
  { id: 'external', label: 'External Directories', icon: FolderLock },
  { id: 'nudges', label: 'Custom Nudges', icon: Sparkles },
  { id: 'customizations', label: 'Customizations', icon: Layers },
  { id: 'background', label: 'Background Agent', icon: Moon },
  { id: 'about', label: 'About Harness', icon: Info },
];

export function SettingsModal() {
  const {
    modalOpen,
    activeTab,
    selectedProjectId,
    closeModal,
    setActiveTab,
    openProjectSettings,
  } = useSettingsStore();
  const { workspaces, activeWorkspaceId, hydrateWorkspaces } = useWorkbenchStore();
  const activeWs = workspaces.find((w) => w.id === activeWorkspaceId) ?? null;

  return (
    <ModalShell open={modalOpen} title="Settings" onClose={closeModal} maxWidthClass="max-w-4xl">
      <div className="flex min-h-[480px] flex-col sm:flex-row">
        <nav className="w-full shrink-0 border-b border-[#262c36] bg-[#131820] p-2.5 sm:w-52 sm:border-b-0 sm:border-r">
          <div className="px-2 pb-1 text-[10px] font-semibold uppercase tracking-wider text-slate-500">
            Settings
          </div>
          <div className="space-y-0.5">
            {TABS.map((t) => {
              const Icon = t.icon;
              const active = activeTab === t.id;
              return (
                <button
                  key={t.id}
                  type="button"
                  onClick={() => setActiveTab(t.id)}
                  className={`flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-left text-xs font-medium transition ${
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

          {workspaces.length > 0 && (
            <div className="mt-4">
              <div className="px-2 pb-1 text-[10px] font-semibold uppercase tracking-wider text-slate-500">
                Projects
              </div>
              <div className="space-y-0.5">
                {workspaces.map((ws) => {
                  const active = activeTab === 'project' && selectedProjectId === ws.id;
                  return (
                    <button
                      key={ws.id}
                      type="button"
                      onClick={() => openProjectSettings(ws.id)}
                      className={`flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-left text-xs font-medium transition ${
                        active
                          ? 'bg-[#212835] text-slate-100'
                          : 'text-slate-400 hover:bg-[#1a202b] hover:text-slate-200'
                      }`}
                    >
                      <Folder className="h-3.5 w-3.5 shrink-0" />
                      <span className="truncate">{ws.name}</span>
                    </button>
                  );
                })}
              </div>
            </div>
          )}
        </nav>

        <div className="min-w-0 flex-1 overflow-y-auto p-5">
          {activeTab === 'general' && <GeneralSettingsTab />}
          {activeTab === 'identity' && <IdentityProfileTab />}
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
          {activeTab === 'customizations' && <CustomizationsTab />}
          {activeTab === 'background' && <BackgroundAgentTab />}
          {activeTab === 'about' && <AboutHarnessTab />}
          {activeTab === 'project' && selectedProjectId && (
            <ProjectDetailTab workspaceId={selectedProjectId} />
          )}
        </div>
      </div>
    </ModalShell>
  );
}
