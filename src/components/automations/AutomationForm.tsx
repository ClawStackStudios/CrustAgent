import { useState } from 'react';
import { Clock } from 'lucide-react';
import type { ModelInfo, WorkspaceSummary } from '../../lib/types';
import type {
  AutomationCadence,
  AutomationConvMode,
  CreateAutomationInput,
} from '../../state/useAutomationsStore';

interface AutomationFormProps {
  workspaces: WorkspaceSummary[];
  defaultWorkspaceId: string | null;
  models: ModelInfo[];
  defaultModelId: string | null;
  onCancel: () => void;
  onCreate: (input: CreateAutomationInput) => Promise<void>;
}

const CADENCE_OPTIONS: { value: AutomationCadence; label: string }[] = [
  { value: 'hourly', label: 'Every hour' },
  { value: 'daily', label: 'Every day' },
  { value: 'weekday', label: 'Every weekday' },
  { value: 'weekly', label: 'Every week' },
  { value: 'custom', label: 'Custom...' },
];

export function AutomationForm({
  workspaces,
  defaultWorkspaceId,
  models,
  defaultModelId,
  onCancel,
  onCreate,
}: AutomationFormProps) {
  const [name, setName] = useState('New Automation');
  const [workspaceId, setWorkspaceId] = useState(
    defaultWorkspaceId ?? workspaces[0]?.id ?? '',
  );
  const [modelId, setModelId] = useState(defaultModelId ?? models[0]?.id ?? '');
  const [convMode, setConvMode] = useState<AutomationConvMode>('same');
  const [cadence, setCadence] = useState<AutomationCadence>('daily');
  const [timeHhmm, setTimeHhmm] = useState('09:00');
  const [cronExpr, setCronExpr] = useState('0 9 * * *');
  const [prompt, setPrompt] = useState('');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const tzLabel = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const canSubmit = name.trim().length > 0 && prompt.trim().length > 0 && workspaceId.length > 0;

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!canSubmit || saving) return;
    setSaving(true);
    setError(null);
    try {
      await onCreate({
        workspace_id: workspaceId,
        name: name.trim(),
        prompt: prompt.trim(),
        model_id: modelId || null,
        conversation_mode: convMode,
        cadence,
        time_hhmm: timeHhmm,
        cron_expr: cadence === 'custom' ? cronExpr.trim() : null,
        enabled: true,
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
      setSaving(false);
    }
  };

  return (
    <form onSubmit={(e) => void handleSubmit(e)} className="mx-auto w-full max-w-2xl space-y-5 p-6">
      <div className="flex items-center justify-between gap-3">
        <input
          type="text"
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="Automation name"
          className="min-w-0 flex-1 bg-transparent text-xl font-semibold text-slate-100 placeholder:text-slate-600 focus:outline-none"
        />
        <div className="flex shrink-0 items-center gap-2">
          <button
            type="button"
            onClick={onCancel}
            className="rounded-lg border border-[#262c36] bg-[#161b22] px-3 py-1.5 text-xs font-medium text-slate-300 transition hover:bg-[#212835]"
          >
            Cancel
          </button>
          <button
            type="submit"
            disabled={!canSubmit || saving}
            className="rounded-lg bg-sky-500 px-3.5 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-sky-400 disabled:opacity-40"
          >
            {saving ? 'Creating…' : 'Create'}
          </button>
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <select
          value={workspaceId}
          onChange={(e) => setWorkspaceId(e.target.value)}
          className="rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-200 focus:border-sky-400 focus:outline-none"
        >
          {workspaces.map((ws) => (
            <option key={ws.id} value={ws.id}>
              {ws.name}
            </option>
          ))}
        </select>

        <select
          value={modelId}
          onChange={(e) => setModelId(e.target.value)}
          className="max-w-[260px] truncate rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1.5 font-mono text-xs text-slate-200 focus:border-sky-400 focus:outline-none"
        >
          {models.length === 0 ? (
            <option value="">Default model</option>
          ) : (
            models.map((m) => (
              <option key={m.id} value={m.id}>
                {m.id}
              </option>
            ))
          )}
        </select>

        <select
          value={convMode}
          onChange={(e) => setConvMode(e.target.value as AutomationConvMode)}
          className="rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-200 focus:border-sky-400 focus:outline-none"
        >
          <option value="same">Same conversation each run</option>
          <option value="new">New conversation each run</option>
        </select>
      </div>

      <p className="text-[11px] text-slate-500">
        Runs locally under the selected workspace&apos;s configured permission mode. Explicitly enabled automations stay armed across restarts.
      </p>

      <div className="space-y-2">
        <div className="text-xs font-medium text-slate-300">Trigger</div>
        <div className="space-y-3 rounded-xl border border-[#262c36] bg-[#131820] p-4">
          <div className="flex items-center gap-2 text-xs font-medium text-slate-200">
            <Clock className="h-3.5 w-3.5 text-sky-400" />
            <span>Scheduled</span>
          </div>
          <div className="flex flex-wrap items-center gap-2 text-xs text-slate-400">
            <select
              value={cadence}
              onChange={(e) => setCadence(e.target.value as AutomationCadence)}
              className="rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs text-slate-100 focus:border-sky-400 focus:outline-none"
            >
              {CADENCE_OPTIONS.map((opt) => (
                <option key={opt.value} value={opt.value}>
                  {opt.label}
                </option>
              ))}
            </select>
            {cadence !== 'custom' && cadence !== 'hourly' && (
              <>
                <span>at</span>
                <input
                  type="time"
                  value={timeHhmm}
                  onChange={(e) => setTimeHhmm(e.target.value)}
                  className="rounded-lg border border-[#262c36] bg-[#0d1117] px-2 py-1 text-xs text-slate-100 focus:border-sky-400 focus:outline-none"
                />
                <span className="font-mono text-[10px] text-slate-500">{tzLabel}</span>
              </>
            )}
            {cadence === 'custom' && (
              <input
                type="text"
                value={cronExpr}
                onChange={(e) => setCronExpr(e.target.value)}
                placeholder="0 9 * * 1-5"
                className="w-44 rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1 font-mono text-xs text-slate-100 focus:border-sky-400 focus:outline-none"
              />
            )}
          </div>
        </div>
      </div>

      <div className="space-y-2">
        <div className="flex items-center gap-2 text-xs font-medium text-slate-300">
          <span>Instructions</span>
          <span className="rounded-full bg-amber-500/15 px-2 py-0.5 text-[10px] font-semibold text-amber-300">
            Required
          </span>
        </div>
        <textarea
          rows={5}
          value={prompt}
          onChange={(e) => setPrompt(e.target.value)}
          placeholder="What should the agent do on each run? For example: summarize new commits and anything that changed overnight."
          className="w-full rounded-xl border border-[#262c36] bg-[#131820] p-3 text-xs leading-relaxed text-slate-100 placeholder:text-slate-600 focus:border-sky-400 focus:outline-none"
        />
      </div>

      {error && (
        <div className="rounded-lg border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-300">
          {error}
        </div>
      )}
    </form>
  );
}
