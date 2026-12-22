import { useState } from 'react';
import { Moon, Play, Sparkles } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { DreamerConfig, DreamTriggerMode } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

const DEFAULT_DREAMER: DreamerConfig = {
  trigger_mode: 'manual',
  idle_minutes: 15,
  cooldown_minutes: 60,
  dreamer_model_id: null,
  include_all_workspaces: true,
  max_sessions_per_dream: 20,
  include_tool_telemetry: true,
  propose_promotions: true,
  propose_merges: true,
  propose_forgets: true,
  propose_whitelist_rules: true,
  custom_focus_prompt: null,
};

export function BackgroundAgentTab() {
  const { settings, models, updateSettings } = useSettingsStore();
  const activeWorkspaceId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const cfg: DreamerConfig = { ...DEFAULT_DREAMER, ...settings.dreamer };

  const [focusDraft, setFocusDraft] = useState(cfg.custom_focus_prompt ?? '');
  const [running, setRunning] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);

  const patchDreamer = (patch: Partial<DreamerConfig>) => {
    void updateSettings({ dreamer: { ...cfg, ...patch } });
  };

  const handleRunNow = async () => {
    setRunning(true);
    setStatusMsg(null);
    try {
      const rep = await ipc.runCorpusDream(activeWorkspaceId);
      setStatusMsg(
        `Dream complete: scanned ${rep.workspaces_scanned} workspace(s), ${rep.sessions_scanned} session(s) → ${rep.proposals.length} proposal(s).`,
      );
    } catch (e) {
      setStatusMsg(formatIpcError(e));
    } finally {
      setRunning(false);
    }
  };

  return (
    <div className="space-y-5">
      <div className="flex items-start justify-between gap-3">
        <div>
          <h3 className="flex items-center gap-2 text-sm font-semibold text-slate-100">
            <Moon className="h-4 w-4 text-violet-400" />
            <span>Global Cross-Conversation Dreamer</span>
          </h3>
          <p className="mt-1 text-xs text-slate-400">
            Strictly read-only offline consolidation across sessions. Surfaces patterns and cleanup
            proposals for your approval—never mutates Brain or rules automatically.
          </p>
        </div>
        <button
          type="button"
          disabled={running}
          onClick={() => void handleRunNow()}
          className="inline-flex shrink-0 items-center gap-1.5 rounded-lg bg-violet-500/20 px-3 py-1.5 text-xs font-medium text-violet-200 ring-1 ring-violet-400/40 transition hover:bg-violet-500/30 disabled:opacity-50"
        >
          <Play className="h-3.5 w-3.5" />
          <span>{running ? 'Dreaming...' : 'Run Dream Now'}</span>
        </button>
      </div>

      {statusMsg && (
        <div className="rounded-lg border border-violet-500/30 bg-violet-500/10 px-3 py-2 text-xs text-violet-200">
          {statusMsg}
        </div>
      )}

      {/* Trigger & Model */}
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <label className="block space-y-1">
          <span className="text-[11px] font-medium text-slate-300">Trigger Mode</span>
          <select
            value={cfg.trigger_mode}
            onChange={(e) => patchDreamer({ trigger_mode: e.target.value as DreamTriggerMode })}
            className="w-full rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs text-slate-200 focus:border-violet-400 focus:outline-none"
          >
            <option value="manual">Manual Only (/dream or Brain tab)</option>
            <option value="on_idle">On Idle (after inactivity)</option>
            <option value="on_session_close">On Session Close</option>
          </select>
        </label>

        <div className="space-y-1.5">
          <label className="block space-y-1">
            <span className="text-[11px] font-medium text-slate-300">Dreamer Model</span>
            <select
              value={cfg.dreamer_model_id ?? ''}
              onChange={(e) => patchDreamer({ dreamer_model_id: e.target.value || null })}
              className="w-full rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs text-slate-200 focus:border-violet-400 focus:outline-none"
            >
              <option value="">Inherit Classifier / Default Model</option>
              {cfg.dreamer_model_id && !models.some((m) => m.id === cfg.dreamer_model_id) && (
                <option value={cfg.dreamer_model_id}>{cfg.dreamer_model_id} (custom)</option>
              )}
              {models.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name} ({m.id})
                </option>
              ))}
            </select>
          </label>
          <div className="flex items-center gap-1.5">
            <input
              type="text"
              value={cfg.dreamer_model_id ?? ''}
              onChange={(e) => patchDreamer({ dreamer_model_id: e.target.value.trim() || null })}
              placeholder="Or enter model ID (e.g. openrouter/free)"
              className="min-w-0 flex-1 rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1 font-mono text-[11px] text-slate-200 placeholder:text-slate-500 focus:border-violet-400 focus:outline-none"
            />
            {cfg.dreamer_model_id && (
              <button
                type="button"
                onClick={() => patchDreamer({ dreamer_model_id: null })}
                className="rounded-lg border border-[#262c36] bg-[#161b22] px-2 py-1 text-[10px] text-slate-400 transition hover:text-slate-100"
              >
                Reset
              </button>
            )}
          </div>
          <p className="font-mono text-[10px] text-slate-500">
            Resolves to:{' '}
            <span className="text-slate-300">
              {cfg.dreamer_model_id
                ? cfg.dreamer_model_id
                : settings.classifier_model_id
                  ? `${settings.classifier_model_id} (classifier)`
                  : settings.default_model_id
                    ? `${settings.default_model_id} (default)`
                    : 'none configured'}
            </span>
          </p>
        </div>
      </div>

      {/* Corpus Scope & Limits */}
      <div className="rounded-xl border border-[#262c36] bg-[#0d1117] p-3.5 space-y-3">
        <div className="grid grid-cols-1 gap-3 sm:grid-cols-3">
          <label className="block space-y-1">
            <span className="text-[11px] text-slate-400">Max Sessions / Pass</span>
            <input
              type="number"
              min={5}
              max={100}
              value={cfg.max_sessions_per_dream}
              onChange={(e) =>
                patchDreamer({
                  max_sessions_per_dream: Math.min(100, Math.max(5, Number(e.target.value) || 20)),
                })
              }
              className="w-full rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1 text-xs text-slate-200"
            />
          </label>
          <label className="block space-y-1">
            <span className="text-[11px] text-slate-400">Idle Minutes</span>
            <input
              type="number"
              min={5}
              max={240}
              disabled={cfg.trigger_mode !== 'on_idle'}
              value={cfg.idle_minutes}
              onChange={(e) =>
                patchDreamer({ idle_minutes: Math.max(5, Number(e.target.value) || 15) })
              }
              className="w-full rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1 text-xs text-slate-200 disabled:opacity-40"
            />
          </label>
          <label className="block space-y-1">
            <span className="text-[11px] text-slate-400">Cooldown (Minutes)</span>
            <input
              type="number"
              min={5}
              max={1440}
              value={cfg.cooldown_minutes}
              onChange={(e) =>
                patchDreamer({ cooldown_minutes: Math.max(5, Number(e.target.value) || 60) })
              }
              className="w-full rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1 text-xs text-slate-200"
            />
          </label>
        </div>

        <div className="flex flex-wrap gap-4 pt-1 text-xs text-slate-300">
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={cfg.include_all_workspaces}
              onChange={(e) => patchDreamer({ include_all_workspaces: e.target.checked })}
            />
            <span>Scan all workspaces</span>
          </label>
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={cfg.include_tool_telemetry}
              onChange={(e) => patchDreamer({ include_tool_telemetry: e.target.checked })}
            />
            <span>Mine command failures &amp; friction</span>
          </label>
        </div>
      </div>

      {/* Proposal Types */}
      <div className="rounded-xl border border-[#262c36] bg-[#0d1117] p-3.5 space-y-2">
        <div className="text-[11px] font-semibold text-slate-300">Enabled Proposal Types</div>
        <div className="grid grid-cols-2 gap-2 text-xs text-slate-300">
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={cfg.propose_promotions}
              onChange={(e) => patchDreamer({ propose_promotions: e.target.checked })}
            />
            <span>Global Promotions</span>
          </label>
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={cfg.propose_merges}
              onChange={(e) => patchDreamer({ propose_merges: e.target.checked })}
            />
            <span>Partial-Truth Merges</span>
          </label>
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={cfg.propose_forgets}
              onChange={(e) => patchDreamer({ propose_forgets: e.target.checked })}
            />
            <span>Stale Cleanup (Forget)</span>
          </label>
          <label className="inline-flex items-center gap-2">
            <input
              type="checkbox"
              checked={cfg.propose_whitelist_rules}
              onChange={(e) => patchDreamer({ propose_whitelist_rules: e.target.checked })}
            />
            <span>Whitelist Suggestions</span>
          </label>
        </div>
      </div>

      {/* Custom Steering */}
      <div className="space-y-1.5">
        <label className="flex items-center gap-1.5 text-[11px] font-medium text-slate-300">
          <Sparkles className="h-3.5 w-3.5 text-violet-400" />
          <span>Custom Dreamer Focus Prompt (optional)</span>
        </label>
        <textarea
          rows={3}
          value={focusDraft}
          onChange={(e) => setFocusDraft(e.target.value)}
          onBlur={() => patchDreamer({ custom_focus_prompt: focusDraft.trim() || null })}
          placeholder="e.g. Pay special attention to Rust/Tauri IPC mismatches and recurring test failures..."
          className="w-full rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-2 text-xs text-slate-200 placeholder:text-slate-500 focus:border-violet-400 focus:outline-none"
        />
      </div>
    </div>
  );
}
