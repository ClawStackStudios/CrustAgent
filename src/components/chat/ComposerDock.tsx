import { useState } from 'react';
import { Minimize2, Send, Square } from 'lucide-react';
import type { ModelInfo, SkillSummary } from '../../lib/types';
import type { UsageState } from '../../state/useChatStreamStore';

interface ComposerDockProps {
  disabled: boolean;
  isStreaming: boolean;
  isCompacting: boolean;
  models: ModelInfo[];
  skills?: SkillSummary[];
  selectedModelId: string;
  usage: UsageState | null;
  compactionThresholdPct: number;
  onSelectModel: (modelId: string) => void;
  onSend: (text: string) => Promise<void>;
  onCancel: () => void;
  onCompact: () => void;
}

export function ComposerDock({
  disabled,
  isStreaming,
  isCompacting,
  models,
  skills = [],
  selectedModelId,
  usage,
  compactionThresholdPct,
  onSelectModel,
  onSend,
  onCancel,
  onCompact,
}: ComposerDockProps) {
  const [draft, setDraft] = useState('');

  const pct =
    usage && usage.contextLimit > 0
      ? Math.min(100, Math.round((usage.totalTokens / usage.contextLimit) * 100))
      : 0;
  const nearLimit = pct >= compactionThresholdPct;

  const slashQuery =
    draft.startsWith('/') && !draft.includes(' ') && !draft.includes('\n')
      ? draft.slice(1).toLowerCase()
      : null;
  const matchingSkills =
    slashQuery !== null
      ? skills.filter((s) => s.name.toLowerCase().includes(slashQuery)).slice(0, 6)
      : [];

  const submit = async () => {
    const text = draft.trim();
    if (!text || disabled || isStreaming) return;
    setDraft('');
    await onSend(text);
  };

  return (
    <div className="border-t border-[#262c36] bg-[#0d1117] px-4 py-3">
      <div className="relative mx-auto max-w-3xl rounded-xl border border-[#262c36] bg-[#131820] p-2.5 shadow-sm focus-within:border-sky-400/50">
        {matchingSkills.length > 0 && (
          <div className="mb-2 rounded-lg border border-[#262c36] bg-[#0d1117] p-1 shadow-lg">
            {matchingSkills.map((sk) => (
              <button
                key={sk.name}
                type="button"
                onClick={() => setDraft(`/${sk.name} `)}
                className="flex w-full items-center justify-between gap-2 rounded-md px-2.5 py-1.5 text-left text-xs transition hover:bg-[#191f2a]"
              >
                <div className="min-w-0">
                  <span className="font-mono font-semibold text-sky-300">/{sk.name}</span>
                  {sk.argument_hint && (
                    <span className="ml-1.5 font-mono text-[10px] text-slate-500">
                      {sk.argument_hint}
                    </span>
                  )}
                  <p className="truncate text-[11px] text-slate-400">{sk.description}</p>
                </div>
                <span className="shrink-0 rounded bg-[#1c2330] px-1.5 py-0.5 font-mono text-[9px] text-slate-400">
                  {sk.scope}
                </span>
              </button>
            ))}
          </div>
        )}

        <textarea
          rows={3}
          disabled={disabled}
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === 'Tab' && matchingSkills.length > 0) {
              e.preventDefault();
              setDraft(`/${matchingSkills[0].name} `);
              return;
            }
            if (
              e.key === 'Enter' &&
              !e.shiftKey &&
              !e.nativeEvent.isComposing &&
              e.keyCode !== 229
            ) {
              e.preventDefault();
              void submit();
            }
          }}
          placeholder={
            disabled
              ? 'Configure OpenRouter API key & select a workspace to start...'
              : 'Ask CrustAgent or type /session-open to reconstruct context... (Enter to send)'
          }
          className="w-full resize-none bg-transparent px-1.5 py-1 text-[13.5px] text-slate-100 placeholder:text-slate-500 focus:outline-none disabled:opacity-50"
        />

        <div className="mt-2 flex flex-wrap items-center justify-between gap-2 border-t border-[#262c36] pt-2">
          {/* Model dropdown */}
          <select
            value={selectedModelId}
            onChange={(e) => onSelectModel(e.target.value)}
            disabled={models.length === 0}
            className="max-w-[260px] truncate rounded-md border border-[#262c36] bg-[#0d1117] px-2 py-1 font-mono text-[11px] text-slate-200 focus:border-sky-400 focus:outline-none"
          >
            {models.length === 0 ? (
              <option value="">No models synced</option>
            ) : (
              <>
                {selectedModelId && !models.some((m) => m.id === selectedModelId) && (
                  <option value={selectedModelId}>{selectedModelId}</option>
                )}
                {models.map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.id} {m.supports_tools ? '· Tools' : ''}
                  </option>
                ))}
              </>
            )}
          </select>

          {/* Context meter + Compact + Send/Stop */}
          <div className="flex items-center gap-2.5">
            {usage && usage.contextLimit > 0 && (
              <div className="flex items-center gap-2">
                <div className="h-1.5 w-20 overflow-hidden rounded-full bg-[#262c36]">
                  <div
                    className={`h-full transition-all ${
                      nearLimit ? 'bg-amber-400' : 'bg-emerald-400'
                    }`}
                    style={{ width: `${pct}%` }}
                  />
                </div>
                <span className="font-mono text-[11px] text-slate-400">
                  {pct}% · {Math.round(usage.totalTokens / 1000)}k/
                  {Math.round(usage.contextLimit / 1000)}k
                </span>
              </div>
            )}

            <button
              type="button"
              disabled={disabled || isStreaming || isCompacting}
              onClick={onCompact}
              className={`inline-flex items-center gap-1 rounded-md border px-2 py-1 text-[11px] font-medium transition disabled:opacity-40 ${
                nearLimit
                  ? 'border-sky-400 bg-sky-400 text-slate-950 hover:bg-sky-300'
                  : 'border-[#262c36] bg-[#0d1117] text-slate-300 hover:border-sky-400/50'
              }`}
              title="Run Pre-Compaction Story Flush and compact older turns"
            >
              <Minimize2 className="h-3 w-3" />
              {isCompacting ? 'Compacting...' : nearLimit ? 'Compact Now' : 'Compact'}
            </button>

            {isStreaming ? (
              <button
                type="button"
                onClick={onCancel}
                className="inline-flex items-center gap-1.5 rounded-lg bg-red-500/90 px-3 py-1.5 text-xs font-semibold text-white transition hover:bg-red-400"
                title="Stop active turn (Ctrl+.)"
              >
                <Square className="h-3 w-3 fill-current" />
                Stop
              </button>
            ) : (
              <button
                type="button"
                disabled={disabled || !draft.trim()}
                onClick={() => void submit()}
                className="inline-flex items-center gap-1.5 rounded-lg bg-sky-400 px-3.5 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-sky-300 disabled:opacity-40"
              >
                <Send className="h-3 w-3" />
                Send
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
