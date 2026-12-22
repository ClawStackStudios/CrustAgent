import { useMemo, useState } from 'react';
import { Check, Loader2, RefreshCw, Search, Zap } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { ModelTestResult } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';
import { StatusPill } from '../shared/StatusPill';

type PriceFilter = 'all' | 'free' | 'paid';

export function DecisionModelSection() {
  const {
    decisionModels,
    syncingDecisionModels,
    settings,
    syncDecisionModels,
    updateSettings,
  } = useSettingsStore();
  const [query, setQuery] = useState('');
  const [priceFilter, setPriceFilter] = useState<PriceFilter>('all');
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
      setTestResult({ ok: false, model_id: selectedModelId, latency_ms: 0, detail: formatIpcError(e) });
    } finally {
      setTesting(false);
    }
  };

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return decisionModels.filter((m) => {
      if (priceFilter === 'free' && !m.is_free) return false;
      if (priceFilter === 'paid' && m.is_free) return false;
      if (!q) return true;
      return m.id.toLowerCase().includes(q) || m.name.toLowerCase().includes(q);
    });
  }, [decisionModels, priceFilter, query]);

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
            {testing ? <Loader2 className="h-3.5 w-3.5 animate-spin" /> : <Zap className="h-3.5 w-3.5 text-emerald-400" />}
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

      <div className="flex flex-wrap items-center gap-2">
        <div className="relative min-w-[200px] flex-1">
          <Search className="pointer-events-none absolute left-3 top-2.5 h-3.5 w-3.5 text-slate-500" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Filter decision models (e.g. jev, clef, gemini)..."
            className="w-full rounded-lg border border-[#262c36] bg-[#0d1117] py-2 pl-8 pr-3 text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
          />
        </div>

        <div className="inline-flex rounded-lg border border-[#262c36] bg-[#0d1117] p-0.5 text-[11px]">
          {(['all', 'free', 'paid'] as PriceFilter[]).map((opt) => (
            <button
              key={opt}
              type="button"
              onClick={() => setPriceFilter(opt)}
              className={`rounded-md px-2.5 py-1 font-medium capitalize transition ${
                priceFilter === opt
                  ? 'bg-[#212835] text-slate-100'
                  : 'text-slate-400 hover:text-slate-200'
              }`}
            >
              {opt}
            </button>
          ))}
        </div>
      </div>

      <div className="max-h-52 space-y-1 overflow-y-auto rounded-lg border border-[#262c36] bg-[#0d1117] p-1.5">
        {filtered.length === 0 ? (
          <div className="px-3 py-5 text-center text-xs text-slate-500">
            {decisionModels.length === 0
              ? 'Click "Sync Decisions" to fetch OpenRouter decision models.'
              : 'No decision models match your filter.'}
          </div>
        ) : (
          filtered.map((m) => {
            const selected = settings.decision_model_id === m.id;
            const priceLabel = m.is_free
              ? 'Free'
              : m.prompt_price_per_m != null
                ? `$${m.prompt_price_per_m.toFixed(2)}/M`
                : 'Paid';
            return (
              <button
                key={m.id}
                type="button"
                onClick={() => void updateSettings({ decision_model_id: m.id })}
                className={`flex w-full items-center justify-between rounded-md px-2.5 py-2 text-left transition ${
                  selected
                    ? 'border border-emerald-400/40 bg-emerald-500/15'
                    : 'border border-transparent hover:bg-[#161b22]'
                }`}
              >
                <div className="min-w-0 pr-2">
                  <div className="flex items-center gap-1.5">
                    {selected && <Check className="h-3.5 w-3.5 shrink-0 text-emerald-400" />}
                    <span className="truncate font-mono text-xs text-slate-100">{m.id}</span>
                  </div>
                </div>
                <div className="flex shrink-0 items-center gap-1.5">
                  <StatusPill tone="slate">{Math.round(m.context_length / 1000)}k ctx</StatusPill>
                  <StatusPill tone={m.is_free ? 'emerald' : 'amber'}>{priceLabel}</StatusPill>
                </div>
              </button>
            );
          })
        )}
      </div>
    </section>
  );
}
