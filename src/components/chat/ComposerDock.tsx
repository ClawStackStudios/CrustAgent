import { useState } from 'react';
import { Minimize2, Send, Square } from 'lucide-react';
import type { ModelInfo } from '../../lib/types';
import type { UsageState } from '../../state/useChatStreamStore';

interface ComposerDockProps {
  disabled: boolean;
  isStreaming: boolean;
  isCompacting: boolean;
  models: ModelInfo[];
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

  const submit = async () => {
    const text = draft.trim();
    if (!text || disabled || isStreaming) return;
    setDraft('');
    await onSend(text);
  };

  return (
    <div className="border-t border-[#262c36] bg-[#0d1117] px-4 py-3">
      <div className="mx-auto max-w-3xl rounded-xl border border-[#262c36] bg-[#131820] p-2.5 shadow-sm focus-within:border-sky-400/50">
        <textarea
          rows={3}
          disabled={disabled}
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => {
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
              : 'Ask CrustAgent to trace, edit, or test... (Enter to send, Shift+Enter for newline)'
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
