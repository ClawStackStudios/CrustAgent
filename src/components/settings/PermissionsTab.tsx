import { useCallback, useEffect, useState } from 'react';
import { AlertTriangle, Cpu, Eraser, Plus, ShieldCheck, Trash2, Zap } from 'lucide-react';
import { ipc } from '../../lib/ipc';
import { useSettingsStore } from '../../state/useSettingsStore';
import type { ClassifierConditionRecord, PermissionMode } from '../../lib/types';
import { WebPermissionsSection } from './WebPermissionsSection';

export function PermissionsTab() {
  const { settings, models, updateSettings } = useSettingsStore();
  const [conditions, setConditions] = useState<ClassifierConditionRecord[]>([]);
  const [condTool, setCondTool] = useState('run_command');
  const [condKind, setCondKind] = useState('command_prefix');
  const [condPattern, setCondPattern] = useState('');
  const [condAction, setCondAction] = useState<'allow' | 'deny'>('allow');
  const [condError, setCondError] = useState<string | null>(null);
  const [sessionCleared, setSessionCleared] = useState(false);

  const classifierMode = settings?.classifier_mode ?? 'manual';
  const classifierModelId = settings?.classifier_model_id ?? '';

  const loadConditions = useCallback(async () => {
    try {
      setConditions(await ipc.listClassifierConditions(null));
    } catch {
      /* ignore if backend unavailable */
    }
  }, []);

  useEffect(() => {
    void loadConditions();
  }, [loadConditions]);

  const setMode = (mode: PermissionMode) => void updateSettings({ global_permission_mode: mode });
  const setClassifierMode = (mode: 'auto' | 'manual') =>
    void updateSettings({ classifier_mode: mode });

  const handleAddCondition = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!condPattern.trim()) return;
    setCondError(null);
    try {
      await ipc.addClassifierCondition({
        workspaceId: null,
        toolMatcher: condTool.trim(),
        conditionKind: condKind,
        pattern: condPattern.trim(),
        action: condAction,
        description: `${condAction} ${condTool} (${condPattern.trim()})`,
      });
      setCondPattern('');
      await loadConditions();
    } catch (err) {
      setCondError(String(err));
    }
  };

  const handleDeleteCondition = async (id: string) => {
    try {
      await ipc.deleteClassifierCondition(id);
      await loadConditions();
    } catch (err) {
      setCondError(String(err));
    }
  };

  const handleClearSessionWhitelist = async () => {
    try {
      await ipc.clearSessionWhitelist(null);
      setSessionCleared(true);
      setTimeout(() => setSessionCleared(false), 2500);
    } catch {
      /* ignore */
    }
  };

  return (
    <div className="space-y-6">
      <section className="space-y-3">
        <div>
          <h3 className="text-sm font-semibold text-slate-100">Default Permission Mode</h3>
          <p className="mt-0.5 text-xs text-slate-400">
            In-workspace reads/writes auto-run; outside-boundary and <code className="font-mono">.git/**</code> writes always gate.
          </p>
        </div>
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
          <button
            type="button"
            onClick={() => setMode('request_review')}
            className={`flex flex-col items-start rounded-xl border p-3.5 text-left transition ${
              settings.global_permission_mode === 'request_review'
                ? 'border-sky-400/50 bg-sky-500/10'
                : 'border-[#262c36] bg-[#0d1117] hover:border-slate-600'
            }`}
          >
            <div className="flex items-center gap-2 text-xs font-semibold text-sky-300">
              <ShieldCheck className="h-4 w-4" />
              <span>Request Review</span>
            </div>
            <p className="mt-1.5 text-[11px] leading-relaxed text-slate-400">
              Every terminal command requires approval (even saved prefix rules).
            </p>
          </button>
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
              <span>Default</span>
            </div>
            <p className="mt-1.5 text-[11px] leading-relaxed text-slate-400">
              Ask for sensitive or novel commands; saved prefix &amp; condition rules auto-run.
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
              <span>Turbo</span>
            </div>
            <p className="mt-1.5 text-[11px] leading-relaxed text-slate-400">
              Auto-runs in-boundary commands under Hard Safety Floor (+ Active Guard if enabled).
            </p>
          </button>
        </div>
        <div className="flex items-start gap-2 rounded-lg border border-amber-500/25 bg-amber-500/5 p-3 text-[11px] text-amber-200/90">
          <AlertTriangle className="mt-0.5 h-3.5 w-3.5 shrink-0 text-amber-400" />
          <span>
            <strong>Honest Turbo Boundary:</strong> Turbo auto-runs shell commands as your OS user; Hard Safety Floor blocks catastrophic patterns.
          </span>
        </div>
      </section>

      <section className="space-y-3 border-t border-[#262c36] pt-5">
        <div className="flex items-center justify-between gap-4">
          <div>
            <div className="flex items-center gap-1.5">
              <Cpu className="h-4 w-4 text-sky-400" />
              <h3 className="text-sm font-semibold text-slate-100">Pre-Execution Classifier Mode</h3>
            </div>
            <p className="mt-0.5 text-xs text-slate-400">
              Orthogonal to Secure/Turbo. <strong>Manual</strong> runs 0ms deterministic rules ($0).{' '}
              <strong>Auto</strong> uses a cheap model for risk summaries &amp; natural-language Option-4 rules.
            </p>
          </div>
          <div className="inline-flex rounded-lg border border-[#262c36] bg-[#0d1117] p-0.5 text-xs">
            {(['manual', 'auto'] as const).map((m) => (
              <button
                key={m}
                type="button"
                onClick={() => setClassifierMode(m)}
                className={`rounded-md px-3 py-1 font-medium capitalize transition ${
                  classifierMode === m ? 'bg-sky-500/20 text-sky-300' : 'text-slate-400 hover:text-slate-200'
                }`}
              >
                {m}
              </button>
            ))}
          </div>
        </div>
        <div className="flex flex-wrap items-center gap-3">
          <label className="text-xs text-slate-400">Classifier Model:</label>
          <select
            value={classifierModelId}
            onChange={(e) =>
              void updateSettings({ classifier_model_id: e.target.value } as Partial<typeof settings>)
            }
            disabled={classifierMode !== 'auto'}
            className="min-w-[220px] flex-1 rounded-md border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs text-slate-200 disabled:opacity-50"
          >
            <option value="">Deterministic fallback only (unset)</option>
            {models.map((m) => (
              <option key={m.id} value={m.id}>{m.name} ({m.id})</option>
            ))}
          </select>
          <button
            type="button"
            onClick={() => void handleClearSessionWhitelist()}
            className="inline-flex items-center gap-1.5 rounded-md border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs text-slate-300 hover:border-amber-400/50 hover:text-amber-200"
          >
            <Eraser className="h-3.5 w-3.5" />
            {sessionCleared ? 'Session Whitelist Cleared' : 'Clear Session Whitelist'}
          </button>
        </div>
      </section>

      <section className="space-y-2.5 border-t border-[#262c36] pt-5">
        <h3 className="text-sm font-semibold text-slate-100">
          Saved Classifier Conditions ({conditions.length})
        </h3>
        {condError && (
          <div className="rounded-md border border-red-500/30 bg-red-500/10 px-3 py-1.5 text-xs text-red-300">{condError}</div>
        )}
        <form onSubmit={(e) => void handleAddCondition(e)} className="flex flex-wrap gap-1.5">
          <input type="text" value={condTool} onChange={(e) => setCondTool(e.target.value)} placeholder="run_command" className="w-28 rounded-md border border-[#262c36] bg-[#0d1117] px-2 py-1.5 font-mono text-xs text-slate-200" />
          <select value={condKind} onChange={(e) => setCondKind(e.target.value)} className="rounded-md border border-[#262c36] bg-[#0d1117] px-2 py-1.5 text-xs text-slate-200">
            <option value="command_prefix">command_prefix</option>
            <option value="path_prefix">path_prefix</option>
            <option value="command_regex">command_regex</option>
            <option value="web_host">web_host</option>
          </select>
          <select value={condAction} onChange={(e) => setCondAction(e.target.value as 'allow' | 'deny')} className="rounded-md border border-[#262c36] bg-[#0d1117] px-2 py-1.5 text-xs text-slate-200">
            <option value="allow">allow</option>
            <option value="deny">deny</option>
          </select>
          <input type="text" value={condPattern} onChange={(e) => setCondPattern(e.target.value)} placeholder="cargo test or /tmp/cache..." className="min-w-[160px] flex-1 rounded-md border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 font-mono text-xs text-slate-200" />
          <button type="submit" disabled={!condPattern.trim()} className="inline-flex items-center gap-1 rounded-md bg-sky-500/20 px-2.5 py-1.5 text-xs font-medium text-sky-200 hover:bg-sky-500/30 disabled:opacity-40">
            <Plus className="h-3.5 w-3.5" /> Add
          </button>
        </form>
        <div className="max-h-36 space-y-1 overflow-y-auto">
          {conditions.map((c) => (
            <div key={c.id} className="flex items-center justify-between rounded-md border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs">
              <span className="truncate font-mono text-slate-200">
                [{c.action}] {c.tool_matcher} · {c.condition_kind}: {c.pattern}
              </span>
              <button type="button" onClick={() => void handleDeleteCondition(c.id)} className="ml-2 rounded p-1 text-slate-500 hover:bg-red-500/15 hover:text-red-300">
                <Trash2 className="h-3 w-3" />
              </button>
            </div>
          ))}
        </div>
      </section>

      <section className="space-y-2.5 border-t border-[#262c36] pt-5">
        <div className="flex items-center justify-between">
          <div>
            <h3 className="text-sm font-semibold text-slate-100">Auto-Compaction Threshold</h3>
            <p className="text-xs text-slate-400">Triggers a Pre-Compaction Story Flush at this context usage.</p>
          </div>
          <span className="font-mono text-xs font-semibold text-sky-300">{settings.compaction_threshold_pct}%</span>
        </div>
        <input
          type="range" min={50} max={90} step={2} value={settings.compaction_threshold_pct}
          onChange={(e) => void updateSettings({ compaction_threshold_pct: Number(e.target.value) })}
          className="w-full accent-sky-400"
        />
      </section>

      <WebPermissionsSection />
    </div>
  );
}
