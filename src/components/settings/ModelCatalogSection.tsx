import { useState } from 'react';
import { Loader2, RefreshCw, Zap } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { ModelTestResult } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { ModelPickerList } from './ModelPickerList';

export function ModelCatalogSection() {
  const { models, syncingModels, settings, syncModels, selectModel } = useSettingsStore();
  const activeConversationId = useWorkbenchStore((s) => s.activeConversationId);
  const [testing, setTesting] = useState(false);
  const [testResult, setTestResult] = useState<ModelTestResult | null>(null);

  const selectedModelId = settings.default_model_id;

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
    <section className="space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="min-w-0">
          <h3 className="text-sm font-semibold text-slate-100">Model Catalog</h3>
          <p className="truncate font-mono text-[11px] text-slate-400">
            Selected: <span className="text-sky-300">{selectedModelId ?? 'none'}</span>
          </p>
        </div>
        <div className="flex items-center gap-2">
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
          <button
            type="button"
            onClick={() => void syncModels(true)}
            disabled={syncingModels}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:border-sky-400/50 disabled:opacity-50"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${syncingModels ? 'animate-spin' : ''}`} />
            {syncingModels ? 'Syncing...' : 'Sync Models'}
          </button>
        </div>
      </div>

      {testResult && (
        <div
          className={`rounded-lg border px-3 py-2 font-mono text-[11px] ${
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
          void selectModel(modelId, activeConversationId);
        }}
        placeholder="Filter OpenRouter models (e.g. claude, gemini, gpt, deepseek)..."
        emptyHint='Click "Sync Models" to fetch available OpenRouter models.'
        showToolsBadge
        showReasoningBadge
        accent="sky"
        maxHeightClass="max-h-64"
      />
    </section>
  );
}
