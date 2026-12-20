import { useCallback, useEffect, useState } from 'react';
import { Lock, SlidersHorizontal } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { CustomizationsOverview } from '../../lib/types';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { CollapsibleSection } from './CollapsibleSection';

interface SessionHooksSectionProps {
  workspaceId: string | null;
}

const SCOPE_BADGE: Record<string, string> = {
  system: 'border-amber-400/30 bg-amber-500/10 text-amber-300',
  global: 'border-sky-400/30 bg-sky-500/10 text-sky-300',
  workspace: 'border-emerald-400/30 bg-emerald-500/10 text-emerald-300',
  plugin: 'border-purple-400/30 bg-purple-500/10 text-purple-300',
};

export function SessionHooksSection({ workspaceId }: SessionHooksSectionProps) {
  const sectionOpen = useBrainPanelStore((s) => s.sectionOpen);
  const toggleSection = useBrainPanelStore((s) => s.toggleSection);
  const [overview, setOverview] = useState<CustomizationsOverview | null>(null);
  const [busyKey, setBusyKey] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  const isOpen = (id: string, defaultVal: boolean) => sectionOpen[id] ?? defaultVal;

  const refresh = useCallback(async () => {
    try {
      const ov = await ipc.listCustomizationsOverview(workspaceId);
      setOverview(ov);
      setError(null);
    } catch (e) {
      setError(formatIpcError(e));
    }
  }, [workspaceId]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const hooks = overview?.hooks ?? [];
  const activeCount = hooks.filter((h) => h.enabled).length;
  const pluginsWithHooks = (overview?.plugins ?? []).filter(
    (p) => p.allow_hooks || p.ignored_hook_paths.length > 0,
  );

  const handleToggleHook = async (
    sourcePath: string,
    hookName: string,
    nextEnabled: boolean,
  ) => {
    const key = `${sourcePath}:${hookName}`;
    setBusyKey(key);
    try {
      const updated = await ipc.toggleUserHook(
        workspaceId,
        sourcePath,
        hookName,
        nextEnabled,
      );
      setOverview(updated);
      setError(null);
    } catch (e) {
      setError(formatIpcError(e));
    } finally {
      setBusyKey(null);
    }
  };

  const handleTogglePluginHooks = async (pluginName: string, allowHooks: boolean) => {
    const key = `plugin-hooks:${pluginName}`;
    setBusyKey(key);
    try {
      const updated = await ipc.togglePluginHooks(workspaceId, pluginName, allowHooks);
      setOverview(updated);
      setError(null);
    } catch (e) {
      setError(formatIpcError(e));
    } finally {
      setBusyKey(null);
    }
  };

  return (
    <CollapsibleSection
      title="Hooks"
      count={activeCount}
      open={isOpen('hooks', false)}
      onToggle={() => toggleSection('hooks', false)}
    >
      {error && (
        <div className="mb-2 rounded border border-rose-500/30 bg-rose-500/10 px-2 py-1 text-[11px] text-rose-300">
          {error}
        </div>
      )}

      {/* Sub-section 1: Active / Loaded Hooks */}
      <div className="mb-3">
        <div className="mb-1.5 flex items-center justify-between text-[10px] font-semibold uppercase tracking-wider text-slate-500">
          <span>Loaded Hooks ({activeCount}/{hooks.length} active)</span>
        </div>
        {hooks.length === 0 ? (
          <p className="text-[11px] text-slate-500">No hooks loaded for this workspace.</p>
        ) : (
          <div className="space-y-1">
            {hooks.map((h) => {
              const scope = (h.scope || h.layer || 'workspace').toLowerCase();
              return (
                <div
                  key={`${scope}:${h.name}:${h.path ?? 'sys'}`}
                  className="flex items-center justify-between gap-2 rounded bg-[#0d1117] px-2 py-1 text-[11px]"
                >
                  <div className="flex min-w-0 items-center gap-1.5">
                    <span
                      className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                        h.enabled ? 'bg-emerald-400' : 'bg-slate-600'
                      }`}
                    />
                    <span className="truncate font-medium text-slate-200" title={h.name}>
                      {h.name}
                    </span>
                  </div>
                  <div className="flex shrink-0 items-center gap-1">
                    <span className="rounded bg-[#161b22] px-1.5 py-0.5 font-mono text-[9px] text-slate-400">
                      {h.event}
                    </span>
                    <span
                      className={`rounded border px-1.5 py-0.5 font-mono text-[9px] uppercase ${
                        SCOPE_BADGE[scope] ?? SCOPE_BADGE.workspace
                      }`}
                    >
                      {scope}
                    </span>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </div>

      {/* Sub-section 2: Custom Hook Toggles */}
      <div className="border-t border-[#1e2430] pt-2.5">
        <div className="mb-1.5 flex items-center gap-1.5 text-[10px] font-semibold uppercase tracking-wider text-slate-500">
          <SlidersHorizontal className="h-3 w-3 text-slate-400" />
          <span>Toggle Custom Hooks</span>
        </div>
        <div className="space-y-1.5">
          {hooks.map((h) => {
            const path = h.path ?? h.source_path ?? null;
            const key = `${path ?? 'sys'}:${h.name}`;
            const isBusy = busyKey === key;
            return (
              <div
                key={`toggle:${key}`}
                className="flex items-center justify-between gap-2 rounded bg-[#0d1117] px-2 py-1.5 text-[11px]"
              >
                <span className="truncate text-slate-300" title={path ?? h.name}>
                  {h.name}
                </span>
                {h.can_toggle && path ? (
                  <button
                    type="button"
                    disabled={isBusy}
                    onClick={() => void handleToggleHook(path, h.name, !h.enabled)}
                    className={`shrink-0 rounded-full px-2 py-0.5 font-mono text-[10px] font-medium transition ${
                      h.enabled
                        ? 'bg-emerald-500/20 text-emerald-300 hover:bg-emerald-500/30'
                        : 'bg-slate-700/60 text-slate-400 hover:bg-slate-700'
                    } disabled:opacity-40`}
                  >
                    {h.enabled ? 'ON' : 'OFF'}
                  </button>
                ) : (
                  <span className="inline-flex shrink-0 items-center gap-1 rounded bg-amber-500/10 px-1.5 py-0.5 font-mono text-[9px] text-amber-300">
                    <Lock className="h-2.5 w-2.5" />
                    System
                  </span>
                )}
              </div>
            );
          })}

          {pluginsWithHooks.length > 0 && (
            <div className="mt-2 space-y-1 border-t border-[#1e2430] pt-2">
              <div className="text-[10px] font-semibold uppercase tracking-wider text-slate-500">
                Plugin Hook Opt-In
              </div>
              {pluginsWithHooks.map((p) => {
                const isBusy = busyKey === `plugin-hooks:${p.name}`;
                const allowed = Boolean(p.allow_hooks);
                return (
                  <div
                    key={`plugin-hook:${p.name}`}
                    className="flex items-center justify-between gap-2 rounded bg-[#0d1117] px-2 py-1.5 text-[11px]"
                  >
                    <span className="truncate text-slate-300">{p.display_name || p.name}</span>
                    <button
                      type="button"
                      disabled={isBusy}
                      onClick={() => void handleTogglePluginHooks(p.name, !allowed)}
                      className={`shrink-0 rounded-full px-2 py-0.5 font-mono text-[10px] font-medium transition ${
                        allowed
                          ? 'bg-purple-500/20 text-purple-300 hover:bg-purple-500/30'
                          : 'bg-slate-700/60 text-slate-400 hover:bg-slate-700'
                      } disabled:opacity-40`}
                    >
                      {allowed ? 'ALLOWED' : 'IGNORED'}
                    </button>
                  </div>
                );
              })}
            </div>
          )}
        </div>
      </div>
    </CollapsibleSection>
  );
}
