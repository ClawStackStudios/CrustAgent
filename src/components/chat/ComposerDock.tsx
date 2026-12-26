import { useEffect, useMemo, useState } from 'react';
import { MessageSquarePlus, Minimize2, Send, Square, X } from 'lucide-react';
import { ipc } from '../../lib/ipc';
import type { ModelInfo, ReasoningEffort, SkillSummary } from '../../lib/types';
import {
  EMPTY_ARTIFACT_COMMENTS,
  useArtifactCommentsStore,
} from '../../state/useArtifactCommentsStore';
import type { UsageState } from '../../state/useChatStreamStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

type SlashCategory = 'builtin' | 'workflow' | 'skill' | 'plugin';
interface SlashCommandItem {
  name: string; category: SlashCategory; description: string; argument_hint?: string | null; scope?: string;
}
interface RawSlashItem {
  name: string; tier?: string; category?: string; kind?: string; description?: string; argument_hint?: string | null; scope?: string;
}

const GROUPS: { key: SlashCategory; label: string; badge: string }[] = [
  { key: 'builtin', label: 'Built-in', badge: 'text-amber-300 bg-amber-500/10 border-amber-400/30' },
  { key: 'workflow', label: 'Workflow', badge: 'text-teal-300 bg-teal-500/10 border-teal-400/30' },
  { key: 'skill', label: 'Skill', badge: 'text-sky-300 bg-sky-500/10 border-sky-400/30' },
  { key: 'plugin', label: 'Plugin', badge: 'text-purple-300 bg-purple-500/10 border-purple-400/30' },
];

const BUILTINS: SlashCommandItem[] = [
  { name: 'goal', category: 'builtin', argument_hint: '<objective>', description: 'Run autonomous goal loop until verified complete' },
  { name: 'cancel-goal', category: 'builtin', description: 'Cancel the active /goal in this conversation' },
  { name: 'plan', category: 'builtin', argument_hint: '[objective]', description: 'Enter read-only planning mode until plan is approved' },
  { name: 'session-open', category: 'builtin', argument_hint: '[intent]', description: 'Lock session for context reconstruction before editing' },
  { name: 'compact', category: 'builtin', argument_hint: '[focus-note]', description: 'Run Story Flush and compact older turns' },
  { name: 'dream', category: 'builtin', description: 'Run cross-conversation Dreamer to surface habits and cleanup proposals' },
  { name: 'distill', category: 'builtin', argument_hint: '[skill|plugin] [session|corpus]', description: 'Reverse-engineer session or corpus into a skill or plugin' },
];

function normalizeCategory(raw: RawSlashItem): SlashCategory {
  const c = (raw.tier ?? raw.category ?? raw.kind ?? '').toLowerCase();
  if (c === 'builtin' || c === 'built-in' || c === 'built_in') return 'builtin';
  if (c === 'workflow') return 'workflow';
  if (c === 'plugin' || raw.scope?.includes('plugin') || raw.name.includes(':')) return 'plugin';
  return 'skill';
}

interface ComposerDockProps {
  disabled: boolean; isStreaming: boolean; isCompacting: boolean;
  models: ModelInfo[]; skills?: SkillSummary[]; workspaceId?: string | null;
  selectedModelId: string; usage: UsageState | null; compactionThresholdPct: number;
  reasoningEffort: ReasoningEffort; onChangeReasoningEffort: (effort: ReasoningEffort) => void;
  onSelectModel: (modelId: string) => void; onSend: (text: string) => Promise<void>;
  onCancel: () => void; onCompact: () => void;
}

export function ComposerDock({
  disabled, isStreaming, isCompacting, models, skills = [], workspaceId,
  selectedModelId, usage, compactionThresholdPct, reasoningEffort, onChangeReasoningEffort, onSelectModel, onSend, onCancel, onCompact,
}: ComposerDockProps) {
  const storeWsId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const effectiveWsId = workspaceId !== undefined ? workspaceId : storeWsId;
  const pendingComments =
    useArtifactCommentsStore((s) => (activeConvId ? s.commentsByConv[activeConvId] : undefined)) ??
    EMPTY_ARTIFACT_COMMENTS;
  const removeComment = useArtifactCommentsStore((s) => s.removeComment);
  const clearComments = useArtifactCommentsStore((s) => s.clearComments);
  const [draft, setDraft] = useState('');
  const [ipcCommands, setIpcCommands] = useState<SlashCommandItem[] | null>(null);
  const [activeIdx, setActiveIdx] = useState(0);

  useEffect(() => {
    let cancelled = false;
    if (!effectiveWsId) { setIpcCommands(null); return; }
    (ipc.listSlashCommands(effectiveWsId) as unknown as Promise<RawSlashItem[]>)
      .then((rows) => {
        if (!cancelled) setIpcCommands(rows.map((r) => ({
          name: r.name.replace(/^\//, ''), category: normalizeCategory(r),
          description: r.description ?? '', argument_hint: r.argument_hint ?? null, scope: r.scope,
        })));
      })
      .catch(() => { if (!cancelled) setIpcCommands(null); });
    return () => { cancelled = true; };
  }, [effectiveWsId]);

  const allCommands = useMemo(() => {
    const fallback: SlashCommandItem[] = skills.map((s) => ({
      name: s.name, category: s.scope.includes('plugin') || s.name.includes(':') ? 'plugin' : 'skill',
      description: s.description, argument_hint: s.argument_hint, scope: s.scope,
    }));
    const seen = new Set<string>();
    return [...BUILTINS, ...(ipcCommands ?? fallback)].filter((item) => {
      if (seen.has(item.name)) return false;
      seen.add(item.name);
      return true;
    });
  }, [ipcCommands, skills]);

  const slashQuery = draft.startsWith('/') && !draft.includes(' ') && !draft.includes('\n')
    ? draft.slice(1).toLowerCase() : null;

  const groupedMatches = useMemo(() => {
    if (slashQuery === null) return [];
    const filtered = allCommands.filter(
      (c) => c.name.toLowerCase().includes(slashQuery) || c.description.toLowerCase().includes(slashQuery),
    );
    return GROUPS.map((g) => ({ ...g, items: filtered.filter((c) => c.category === g.key) }))
      .filter((g) => g.items.length > 0);
  }, [allCommands, slashQuery]);

  const flatMatches = useMemo(() => groupedMatches.flatMap((g) => g.items), [groupedMatches]);
  const safeIdx = flatMatches.length > 0 ? Math.min(activeIdx, flatMatches.length - 1) : 0;
  useEffect(() => { setActiveIdx(0); }, [slashQuery]);

  const pct = usage && usage.contextLimit > 0
    ? Math.min(100, Math.round((usage.totalTokens / usage.contextLimit) * 100)) : 0;
  const nearLimit = pct >= compactionThresholdPct;
  const supportsReasoning = Boolean(models.find((m) => m.id === selectedModelId)?.supports_reasoning);

  const submit = async () => {
    const text = draft.trim();
    if ((!text && pendingComments.length === 0) || disabled || isStreaming) return;
    setDraft('');
    await onSend(text || 'Please address my artifact line comments above.');
  };

  return (
    <div className="@container bg-[#0d1117] px-4 pb-3.5 pt-1.5">
      <div className="relative mx-auto max-w-3xl rounded-[14px] border border-[#262c36] bg-[#131820] p-2.5 shadow-sm transition-colors focus-within:border-sky-400/50">
        {pendingComments.length > 0 && activeConvId && (
          <div className="mb-2 flex flex-wrap items-center gap-1.5 rounded-lg border border-sky-500/30 bg-sky-500/10 px-2.5 py-1.5 text-[11px]">
            <MessageSquarePlus className="h-3.5 w-3.5 shrink-0 text-sky-400" />
            <span className="font-medium text-sky-200">
              {pendingComments.length} artifact {pendingComments.length === 1 ? 'comment' : 'comments'}:
            </span>
            {pendingComments.map((c) => (
              <span
                key={c.id}
                title={c.comment}
                className="inline-flex items-center gap-1 rounded bg-[#0d1117] px-1.5 py-0.5 font-mono text-[10px] text-sky-300"
              >
                {c.filename}:L{c.lineNumber}
                <button
                  type="button"
                  onClick={() => removeComment(activeConvId, c.id)}
                  className="text-slate-400 hover:text-white"
                  title="Remove comment"
                >
                  <X className="h-2.5 w-2.5" />
                </button>
              </span>
            ))}
            <button
              type="button"
              onClick={() => clearComments(activeConvId)}
              className="ml-auto text-[10px] text-slate-400 hover:text-slate-200"
            >
              Clear
            </button>
          </div>
        )}
        {flatMatches.length > 0 && (
          <div className="mb-2 max-h-60 overflow-y-auto rounded-lg border border-[#262c36] bg-[#0d1117] p-1.5 shadow-lg">
            {groupedMatches.map((grp) => (
              <div key={grp.key} className="mb-1.5 last:mb-0">
                <div className="px-2 py-0.5 font-mono text-[10px] font-semibold uppercase tracking-wider text-slate-500">
                  {grp.label}
                </div>
                {grp.items.map((item) => (
                  <button
                    key={`${grp.key}:${item.name}`}
                    type="button"
                    onClick={() => setDraft(`/${item.name} `)}
                    className={`flex w-full items-center justify-between gap-2 rounded-md px-2.5 py-1.5 text-left text-xs transition ${
                      flatMatches[safeIdx]?.name === item.name ? 'bg-[#191f2a]' : 'hover:bg-[#191f2a]'
                    }`}
                  >
                    <div className="min-w-0">
                      <span className="font-mono font-semibold text-sky-300">/{item.name}</span>
                      {item.argument_hint && (
                        <span className="ml-1.5 font-mono text-[10px] text-slate-500">{item.argument_hint}</span>
                      )}
                      <p className="truncate text-[11px] text-slate-400">{item.description}</p>
                    </div>
                    <span className={`shrink-0 rounded border px-1.5 py-0.5 font-mono text-[9px] ${grp.badge}`}>
                      {item.scope ?? grp.label}
                    </span>
                  </button>
                ))}
              </div>
            ))}
          </div>
        )}

        <textarea
          rows={3}
          disabled={disabled}
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onKeyDown={(e) => {
            if (flatMatches.length > 0 && e.key === 'ArrowDown') {
              e.preventDefault(); setActiveIdx((i) => (i + 1) % flatMatches.length); return;
            }
            if (flatMatches.length > 0 && e.key === 'ArrowUp') {
              e.preventDefault(); setActiveIdx((i) => (i - 1 + flatMatches.length) % flatMatches.length); return;
            }
            if (e.key === 'Tab' && flatMatches.length > 0) {
              e.preventDefault(); setDraft(`/${flatMatches[safeIdx].name} `); return;
            }
            if (e.key === 'Enter' && !e.shiftKey && !e.nativeEvent.isComposing && e.keyCode !== 229) {
              e.preventDefault(); void submit();
            }
          }}
          placeholder={disabled
            ? 'Configure OpenRouter API key & select a workspace to start...'
            : 'Ask CrustAgent, @rule:<name> for rules, or / for commands... (Enter to send)'}
          className="min-h-[72px] w-full resize-none bg-transparent px-1.5 py-1 text-[13.5px] leading-relaxed text-slate-100 placeholder:text-slate-500 focus:outline-none disabled:opacity-50"
        />

        <div className="mt-1.5 flex flex-wrap items-center justify-between gap-2 pt-1">
          <div className="flex items-center gap-2">
            <select
              value={selectedModelId}
              onChange={(e) => onSelectModel(e.target.value)}
              disabled={models.length === 0}
              className="max-w-[230px] truncate rounded-md border border-[#262c36] bg-[#0d1117] px-2 py-1 font-mono text-[11px] text-slate-200 focus:border-sky-400 focus:outline-none"
            >
              {models.length === 0 ? (
                <option value="">No models synced</option>
              ) : (
                <>
                  {selectedModelId && !models.some((m) => m.id === selectedModelId) && (
                    <option value={selectedModelId}>{selectedModelId}</option>
                  )}
                  {models.map((m) => (
                    <option key={m.id} value={m.id}>{m.id} {m.supports_tools ? '· Tools' : ''}</option>
                  ))}
                </>
              )}
            </select>
            {supportsReasoning && (
              <select
                value={reasoningEffort}
                onChange={(e) => onChangeReasoningEffort(e.target.value as ReasoningEffort)}
                title="Thinking / reasoning effort for reasoning-capable models"
                className="rounded-md border border-violet-500/30 bg-[#0d1117] px-2 py-1 font-mono text-[11px] text-violet-200 focus:border-violet-400 focus:outline-none"
              >
                <option value="default">Think: Auto</option>
                <option value="off">Think: Off</option>
                <option value="low">Think: Low</option>
                <option value="medium">Think: Med</option>
                <option value="high">Think: High</option>
              </select>
            )}
            <span className="hidden font-mono text-[10px] text-slate-500 @min-[540px]:inline">
              / commands · @rule:&lt;name&gt;
            </span>
          </div>

          <div className="flex items-center gap-2.5">
            {usage && usage.contextLimit > 0 && (
              <div className="flex items-center gap-2">
                <div className="h-1.5 w-20 overflow-hidden rounded-full bg-[#262c36]">
                  <div className={`h-full transition-all ${nearLimit ? 'bg-amber-400' : 'bg-emerald-400'}`} style={{ width: `${pct}%` }} />
                </div>
                <span className="font-mono text-[11px] text-slate-400">
                  {pct}% · {Math.round(usage.totalTokens / 1000)}k/{Math.round(usage.contextLimit / 1000)}k
                </span>
              </div>
            )}

            <button
              type="button"
              disabled={disabled || isStreaming || isCompacting}
              onClick={onCompact}
              className={`inline-flex items-center gap-1 rounded-md border px-2 py-1 text-[11px] font-medium transition disabled:opacity-40 ${
                nearLimit ? 'border-sky-400 bg-sky-400 text-slate-950 hover:bg-sky-300' : 'border-[#262c36] bg-[#0d1117] text-slate-300 hover:border-sky-400/50'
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
