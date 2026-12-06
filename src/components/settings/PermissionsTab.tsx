import { AlertTriangle, ShieldCheck, Zap } from 'lucide-react';
import { useSettingsStore } from '../../state/useSettingsStore';
import type { PermissionMode } from '../../lib/types';
import { WebPermissionsSection } from './WebPermissionsSection';

export function PermissionsTab() {
  const { settings, updateSettings } = useSettingsStore();

  const setMode = (mode: PermissionMode) => {
    void updateSettings({ global_permission_mode: mode });
  };

  return (
    <div className="space-y-6">
      <section className="space-y-3">
        <div>
          <h3 className="text-sm font-semibold text-slate-100">Default Permission Mode</h3>
          <p className="mt-0.5 text-xs text-slate-400">
            Reads and writes inside the active workspace (and explicitly allowed external dirs) auto-run.
            Access outside the boundary and writes inside <code className="font-mono">.git/**</code> always gate.
          </p>
        </div>

        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <button
            type="button"
            onClick={() => setMode('secure')}
            className={`flex flex-col items-start rounded-xl border p-3.5 text-left transition ${
              settings.global_permission_mode === 'secure'
                ? 'border-emerald-400/50 bg-emerald-500/10'
                : 'border-[#262c36] bg-[#0d1117] hover:border-slate-600'
            }`}
          >
            <div className="flex items-center gap-2 text-xs font-semibold text-emerald-300">
              <ShieldCheck className="h-4 w-4" />
              <span>Secure Mode (Recommended)</span>
            </div>
            <p className="mt-1.5 text-[11px] leading-relaxed text-slate-400">
              Every terminal command prompts for approval unless matched by an injection-safe saved
              command prefix rule.
            </p>
          </button>

          <button
            type="button"
            onClick={() => setMode('turbo')}
            className={`flex flex-col items-start rounded-xl border p-3.5 text-left transition ${
              settings.global_permission_mode === 'turbo'
                ? 'border-amber-400/50 bg-amber-500/10'
                : 'border-[#262c36] bg-[#0d1117] hover:border-slate-600'
            }`}
          >
            <div className="flex items-center gap-2 text-xs font-semibold text-amber-300">
              <Zap className="h-4 w-4" />
              <span>Turbo Mode (Hard Safety Floor Active)</span>
            </div>
            <p className="mt-1.5 text-[11px] leading-relaxed text-slate-400">
              Auto-runs in-boundary terminal commands. Hard Safety Floor still blocks catastrophic
              commands, keyring probes, and explicit out-of-boundary paths.
            </p>
          </button>
        </div>

        <div className="flex items-start gap-2 rounded-lg border border-amber-500/25 bg-amber-500/5 p-3 text-[11px] text-amber-200/90">
          <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-400" />
          <span>
            <strong>Honest Turbo Boundary:</strong> Turbo auto-runs shell commands as your OS user.
            The Hard Safety Floor blocks catastrophic shell patterns and credential-store probes,
            not arbitrary Python/Node scripts executed inside the workspace.
          </span>
        </div>
      </section>

      <section className="space-y-2.5">
        <div className="flex items-center justify-between">
          <div>
            <h3 className="text-sm font-semibold text-slate-100">Auto-Compaction Threshold</h3>
            <p className="text-xs text-slate-400">
              Triggers a Pre-Compaction Story Flush and summarizes older turns at this context usage.
            </p>
          </div>
          <span className="font-mono text-xs font-semibold text-sky-300">
            {settings.compaction_threshold_pct}%
          </span>
        </div>
        <input
          type="range"
          min={50}
          max={90}
          step={2}
          value={settings.compaction_threshold_pct}
          onChange={(e) =>
            void updateSettings({ compaction_threshold_pct: Number(e.target.value) })
          }
          className="w-full accent-sky-400"
        />
      </section>

      <WebPermissionsSection />
    </div>
  );
}
