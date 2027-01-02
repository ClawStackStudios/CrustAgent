import { useMemo, useState } from 'react';
import { Check, Search } from 'lucide-react';
import type { ModelInfo } from '../../lib/types';
import { StatusPill } from '../shared/StatusPill';

type PriceFilter = 'all' | 'free' | 'paid';
type AccentTone = 'sky' | 'emerald' | 'violet';

const ACCENT_STYLES: Record<AccentTone, { row: string; check: string; focus: string }> = {
  sky: {
    row: 'border border-sky-400/40 bg-sky-500/15',
    check: 'text-sky-400',
    focus: 'focus:border-sky-400',
  },
  emerald: {
    row: 'border border-emerald-400/40 bg-emerald-500/15',
    check: 'text-emerald-400',
    focus: 'focus:border-emerald-400',
  },
  violet: {
    row: 'border border-violet-400/40 bg-violet-500/15',
    check: 'text-violet-400',
    focus: 'focus:border-violet-400',
  },
};

export interface ModelPickerListProps {
  models: ModelInfo[];
  selectedModelId: string | null;
  onSelect: (modelId: string) => void;
  placeholder?: string;
  emptyHint?: string;
  noMatchHint?: string;
  showToolsBadge?: boolean;
  showReasoningBadge?: boolean;
  accent?: AccentTone;
  maxHeightClass?: string;
}

export function ModelPickerList({
  models,
  selectedModelId,
  onSelect,
  placeholder = 'Filter OpenRouter models (e.g. gemini, claude, gpt, deepseek)...',
  emptyHint = 'Click "Sync Models" to fetch available OpenRouter models.',
  noMatchHint = 'No models match your filter.',
  showToolsBadge = false,
  showReasoningBadge = false,
  accent = 'sky',
  maxHeightClass = 'max-h-52',
}: ModelPickerListProps) {
  const [query, setQuery] = useState('');
  const [priceFilter, setPriceFilter] = useState<PriceFilter>('all');
  const styles = ACCENT_STYLES[accent];

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return models.filter((m) => {
      if (priceFilter === 'free' && !m.is_free) return false;
      if (priceFilter === 'paid' && m.is_free) return false;
      if (!q) return true;
      return m.id.toLowerCase().includes(q) || m.name.toLowerCase().includes(q);
    });
  }, [models, priceFilter, query]);

  return (
    <div className="space-y-2.5">
      <div className="flex flex-wrap items-center gap-2">
        <div className="relative min-w-[200px] flex-1">
          <Search className="pointer-events-none absolute left-3 top-2.5 h-3.5 w-3.5 text-slate-500" />
          <input
            type="text"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={placeholder}
            className={`w-full rounded-lg border border-[#262c36] bg-[#0d1117] py-2 pl-8 pr-3 text-xs text-slate-100 placeholder:text-slate-500 focus:outline-none ${styles.focus}`}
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

      <div className={`${maxHeightClass} space-y-1 overflow-y-auto rounded-lg border border-[#262c36] bg-[#0d1117] p-1.5`}>
        {filtered.length === 0 ? (
          <div className="px-3 py-5 text-center text-xs text-slate-500">
            {models.length === 0 ? emptyHint : noMatchHint}
          </div>
        ) : (
          filtered.map((m) => {
            const selected = selectedModelId === m.id;
            const priceLabel = m.is_free
              ? 'Free'
              : m.prompt_price_per_m != null
                ? `$${m.prompt_price_per_m.toFixed(2)}/M`
                : 'Paid';
            return (
              <button
                key={m.id}
                type="button"
                onClick={() => onSelect(m.id)}
                className={`flex w-full items-center justify-between rounded-md px-2.5 py-2 text-left transition ${
                  selected ? styles.row : 'border border-transparent hover:bg-[#161b22]'
                }`}
              >
                <div className="min-w-0 pr-2">
                  <div className="flex items-center gap-1.5">
                    {selected && <Check className={`h-3.5 w-3.5 shrink-0 ${styles.check}`} />}
                    <span className="truncate font-mono text-xs text-slate-100">{m.id}</span>
                  </div>
                </div>
                <div className="flex shrink-0 items-center gap-1.5">
                  <StatusPill tone="slate">{Math.round(m.context_length / 1000)}k ctx</StatusPill>
                  {showToolsBadge && m.supports_tools && <StatusPill tone="cyan">Tools</StatusPill>}
                  {showReasoningBadge && m.supports_reasoning && (
                    <StatusPill tone="violet">Reasoning</StatusPill>
                  )}
                  <StatusPill tone={m.is_free ? 'emerald' : 'amber'}>{priceLabel}</StatusPill>
                </div>
              </button>
            );
          })
        )}
      </div>
    </div>
  );
}
