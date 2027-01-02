import { useState } from 'react';
import { Loader2, RefreshCw, Zap } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { ModelTestResult } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';
import { ModelPickerList } from './ModelPickerList';

export function DecisionModelSection() {
  const {
    decisionModels,
    syncingDecisionModels,
    settings,
    syncDecisionModels,
    updateSettings,
  } = useSettingsStore();
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<ModelTestResult | null>(null);

  const enabled = Boolean(settings.decision_model_enabled);
  const selectedModelId = settings.decision_model_id ?? null;

  const handleTest = async () => {
    if (!selectedModelId || testing) return;
    setTesting(true);
    setTestResult(null);
    try {
      setTestResult(await ipc.testDecisionModel(selectedModelId));
    } catch (e) {
      setTestResult({
        ok: false,
        model_id: selectedModelId,
        latency_ms: 0,
        detail: formatIpcError(e),
      });
    } finally {
      setTesting(false);
    }
  };

  return (
    <section className="space-y-3 border-t border-[#262c36] pt-5">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="min-w-0">
          <h3 className="text-sm font-semibold text-slate-100">Decision Model</h3>
          <p className="truncate font-mono text-[11px] text-slate-400">
            Selected: <span className="text-emerald-300">{selectedModelId ?? 'none'}</span>
          </p>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            role="switch"
            aria-checked={enabled}
            onClick={() => void updateSettings({ decision_model_enabled: !enabled })}
            className={`inline-flex items-center gap-2 rounded-full border px-3 py-1 text-xs font-medium transition ${
              enabled
                ? 'border-emerald-400/50 bg-emerald-500/15 text-emerald-300'
                : 'border-[#262c36] bg-[#0d1117] text-slate-400 hover:text-slate-200'
            }`}
          >
            <span
              className={`h-2 w-2 rounded-full ${enabled ? 'bg-emerald-400' : 'bg-slate-600'}`}
            />
            {enabled ? 'Enabled' : 'Disabled'}
          </button>

          <button
            type="button"
            onClick={() => void handleTest()}
            disabled={!selectedModelId || testing}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:border-emerald-400/50 disabled:opacity-50"
          >
            {testing ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <Zap className="h-3.5 w-3.5 text-emerald-400" />
            )}
            {testing ? 'Testing...' : 'Test'}
          </button>

          <button
            type="button"
            onClick={() => void syncDecisionModels(true)}
            disabled={syncingDecisionModels}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:border-sky-400/50 disabled:opacity-50"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${syncingDecisionModels ? 'animate-spin' : ''}`} />
            {syncingDecisionModels ? 'Syncing...' : 'Sync Decisions'}
          </button>
        </div>
      </div>

      {testResult && (
        <div
          className={`rounded-lg border px-3 py-2 font-mono text-[11px] break-words ${
            testResult.ok
              ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-300'
              : 'border-rose-500/30 bg-rose-500/10 text-rose-300'
          }`}
        >
          {testResult.ok ? 'OK' : 'FAIL'} · {testResult.latency_ms}ms · {testResult.detail}
        </div>
      )}

      <ModelPickerList
        models={decisionModels}
        selectedModelId={selectedModelId}
        onSelect={(modelId) => {
          setTestResult(null);
          void updateSettings({ decision_model_id: modelId });
        }}
        placeholder="Filter decision models (e.g. jev, clef, gemini)..."
        emptyHint='Click "Sync Decisions" to fetch OpenRouter decision models.'
        noMatchHint="No decision models match your filter."
        accent="emerald"
      />
    </section>
  );
}
