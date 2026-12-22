import { useMemo, useState } from 'react';
import { Check, Loader2, RefreshCw, Search, Zap } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { ModelTestResult } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { StatusPill } from '../shared/StatusPill';

export function ModelCatalogSection() {
  const { models, syncingModels, settings, syncModels, selectModel } = useSettingsStore();
  const activeConversationId = useWorkbenchStore((s) => s.activeConversationId);
  const [modelQuery, setModelQuery] = useState('');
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
      setTestResult({ ok: false, model_id: selectedModelId, latency_ms: 0, detail: formatIpcError(e) });
    } finally {
      setTesting(false);
    }
  };

  const filteredModels = useMemo(() => {
    const q = modelQuery.trim().toLowerCase();
    return q
      ? models.filter(
          (m) => m.id.toLowerCase().includes(q) || m.name.toLowerCase().includes(q),
        )
      : models;
  }, [models, modelQuery]);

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
            {testing ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : <Zap className="h-3.5 w-3.5 text-sky-400" />}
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

      <div className="relative">
        <Search className="pointer-events-none absolute left-3 top-2.5 h-3.5 w-3.5 text-slate-500" />
        <input
          type="text"
          value={modelQuery}
          onChange={(e) => setModelQuery(e.target.value)}
          placeholder="Filter OpenRouter models (e.g. claude, gemini, gpt, deepseek)..."
          className="w-full rounded-lg border border-[#262c36] bg-[#0d1117] py-2 pl-8 pr-3 text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
        />
      </div>

      <div className="max-h-64 space-y-1 overflow-y-auto rounded-lg border border-[#262c36] bg-[#0d1117] p-1.5">
        {filteredModels.length === 0 ? (
          <div className="px-3 py-6 text-center text-xs text-slate-500">
            {models.length === 0
              ? 'Click "Sync Models" to fetch available OpenRouter models.'
              : 'No models match your filter.'}
          </div>
        ) : (
          filteredModels.map((m) => {
            const selected = settings.default_model_id === m.id;
            return (
              <button
                key={m.id}
                type="button"
                onClick={() => void selectModel(m.id, activeConversationId)}
                className={`flex w-full items-center justify-between rounded-md px-2.5 py-2 text-left transition ${
                  selected
                    ? 'border border-sky-400/40 bg-sky-500/15'
                    : 'border border-transparent hover:bg-[#161b22]'
                }`}
              >
                <div className="min-w-0 pr-2">
                  <div className="flex items-center gap-1.5">
                    {selected && <Check className="h-3.5 w-3.5 shrink-0 text-sky-400" />}
                    <span className="truncate font-mono text-xs text-slate-100">{m.id}</span>
                  </div>
                </div>
                <div className="flex shrink-0 items-center gap-1.5">
                  <StatusPill tone="slate">{Math.round(m.context_length / 1000)}k ctx</StatusPill>
                  {m.supports_tools && <StatusPill tone="cyan">Tools</StatusPill>}
                  {m.supports_reasoning && <StatusPill tone="violet">Reasoning</StatusPill>}
                </div>
              </button>
            );
          })
        )}
      </div>
    </section>
  );
}
