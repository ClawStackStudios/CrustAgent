import { useState } from 'react';
import { Loader2, X, Zap } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { ModelTestResult } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';
import { ModelPickerList } from './ModelPickerList';

export function ClassifierModelSection() {
  const { models, settings, updateSettings } = useSettingsStore();
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<ModelTestResult | null>(null);

  const selectedModelId = settings.classifier_model_id ?? null;

  const handleTest = async () => {
    if (!selectedModelId || testing) return;
    setTesting(true);
    setTestResult(null);
    try {
      setTestResult(await ipc.testChatModel(selectedModelId));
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
          <h3 className="text-sm font-semibold text-slate-100">Classifier Model</h3>
          <p className="truncate font-mono text-[11px] text-slate-400">
            Selected:{' '}
            <span className="text-sky-300">
              {selectedModelId ?? 'none (deterministic fallback)'}
            </span>
          </p>
          <p className="mt-0.5 text-[11px] text-slate-500">
            Used by the Background Watcher gate and slow-lane Gephyros conscience; leave unset for $0 deterministic mode.
          </p>
        </div>

        <div className="flex items-center gap-2">
          {selectedModelId && (
            <button
              type="button"
              onClick={() => {
                setTestResult(null);
                void updateSettings({ classifier_model_id: null });
              }}
              className="inline-flex items-center gap-1 rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs font-medium text-slate-400 transition hover:text-slate-100"
            >
              <X className="h-3.5 w-3.5" />
              Clear
            </button>
          )}
          <button
            type="button"
            onClick={() => void handleTest()}
            disabled={!selectedModelId || testing}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:border-sky-400/50 disabled:opacity-50"
          >
            {testing ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin" />
            ) : (
              <Zap className="h-3.5 w-3.5 text-sky-400" />
            )}
            {testing ? 'Testing...' : 'Test'}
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
        models={models}
        selectedModelId={selectedModelId}
        onSelect={(modelId) => {
          setTestResult(null);
          void updateSettings({ classifier_model_id: modelId });
        }}
        placeholder="Filter classifier models (e.g. gemini-flash, haiku, gpt-mini)..."
        emptyHint='Click "Sync Models" above to fetch OpenRouter models.'
        showToolsBadge
        accent="sky"
      />
    </section>
  );
}
