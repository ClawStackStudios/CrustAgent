import { useEffect, useMemo, useState } from 'react';
import { Maximize2, MessageSquarePlus, Minimize2, Send, Square, X } from 'lucide-react';
import { ipc } from '../../lib/ipc';
import type { ModelInfo, ReasoningEffort, SkillSummary } from '../../lib/types';
import {
  EMPTY_ARTIFACT_COMMENTS,
  useArtifactCommentsStore,
} from '../../state/useArtifactCommentsStore';
import type { UsageState } from '../../state/useChatStreamStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import {
  BUILTIN_COMMANDS,
  ComposerSlashMenu,
  normalizeSlashCategory,
  type RawSlashItem,
  SLASH_GROUPS,
  type SlashCommandItem,
} from './ComposerSlashMenu';
import { RichMarkdownInput } from './RichMarkdownInput';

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
  const [expanded, setExpanded] = useState(false);
  const [ipcCommands, setIpcCommands] = useState<SlashCommandItem[] | null>(null);
  const [activeIdx, setActiveIdx] = useState(0);

  useEffect(() => {
    let cancelled = false;
    if (!effectiveWsId) { setIpcCommands(null); return; }
    (ipc.listSlashCommands(effectiveWsId) as unknown as Promise<RawSlashItem[]>)
      .then((rows) => {
        if (!cancelled) setIpcCommands(rows.map((r) => ({
          name: r.name.replace(/^\//, ''), category: normalizeSlashCategory(r),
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
    return [...BUILTIN_COMMANDS, ...(ipcCommands ?? fallback)].filter((item) => {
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
    return SLASH_GROUPS.map((g) => ({ ...g, items: filtered.filter((c) => c.category === g.key) }))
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
    setExpanded(false);
    await onSend(text || 'Please address my artifact line comments above.');
  };

  const handleSlashNav = (key: 'ArrowDown' | 'ArrowUp' | 'Tab') => {
    if (flatMatches.length === 0) return;
    if (key === 'ArrowDown') setActiveIdx((i) => (i + 1) % flatMatches.length);
    else if (key === 'ArrowUp') setActiveIdx((i) => (i - 1 + flatMatches.length) % flatMatches.length);
    else setDraft(`/${flatMatches[safeIdx].name} `);
  };

  const composerCard = (
    <div
      className={`relative flex flex-col border border-[#262c36] bg-[#131820] p-3 shadow-sm transition-colors focus-within:border-sky-400/50 ${
        expanded
          ? 'mx-auto h-full w-full max-w-4xl rounded-[24px] shadow-2xl'
          : 'mx-auto max-w-3xl rounded-[20px]'
      }`}
    >
      {/* Top-left expand / full-screen editor toggle */}
      <div className="mb-1 flex items-center justify-between gap-2">
        <button
          type="button"
          onClick={() => setExpanded((v) => !v)}
          title={
            expanded
              ? 'Exit full-screen editor (Esc)'
              : 'Expand to full-screen Markdown editor'
          }
          aria-label={expanded ? 'Exit full-screen editor' : 'Expand full-screen editor'}
          className="inline-flex items-center gap-1.5 rounded-full px-2 py-1 text-[11px] text-slate-400 transition hover:bg-[#1c2432] hover:text-slate-100"
        >
          {expanded ? <Minimize2 className="h-3.5 w-3.5" /> : <Maximize2 className="h-3.5 w-3.5" />}
          {expanded && <span>Full-Screen Editor</span>}
        </button>
        {expanded && (
          <span className="font-mono text-[10px] text-slate-500">
            Enter = newline · Ctrl+Enter = send · Esc = exit
          </span>
        )}
      </div>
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
          <ComposerSlashMenu
            groupedMatches={groupedMatches}
            activeName={flatMatches[safeIdx]?.name}
            onSelect={(name) => setDraft(`/${name} `)}
          />
        )}

        <RichMarkdownInput
          value={draft}
          disabled={disabled}
          expanded={expanded}
          slashMenuOpen={flatMatches.length > 0}
          placeholder={disabled
            ? 'Configure OpenRouter API key & select a workspace to start...'
            : 'Ask CrustAgent (# heading, - list, **bold**, / commands)...'}
          onChange={setDraft}
          onSubmit={() => void submit()}
          onSlashNav={handleSlashNav}
          onExitExpanded={() => setExpanded(false)}
        />

        <div className="mt-1.5 flex shrink-0 flex-wrap items-center justify-between gap-2 pt-1">
          <div className="flex items-center gap-2">
            <select
              value={selectedModelId}
              onChange={(e) => onSelectModel(e.target.value)}
              disabled={models.length === 0}
              className="max-w-[230px] truncate rounded-full border border-[#262c36] bg-[#0d1117] px-2.5 py-1 font-mono text-[11px] text-slate-200 focus:border-sky-400 focus:outline-none"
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
                className="rounded-full border border-violet-500/30 bg-[#0d1117] px-2.5 py-1 font-mono text-[11px] text-violet-200 focus:border-violet-400 focus:outline-none"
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
              className={`inline-flex items-center gap-1 rounded-full border px-2.5 py-1 text-[11px] font-medium transition disabled:opacity-40 ${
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
                className="inline-flex items-center gap-1.5 rounded-full bg-red-500/90 px-3.5 py-1.5 text-xs font-semibold text-white transition hover:bg-red-400"
                title="Stop active turn (Ctrl+.)"
              >
                <Square className="h-3 w-3 fill-current" />
                Stop
              </button>
            ) : (
              <button
                type="button"
                disabled={disabled || (!draft.trim() && pendingComments.length === 0)}
                onClick={() => void submit()}
                className="inline-flex items-center gap-1.5 rounded-full bg-sky-400 px-4 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-sky-300 disabled:opacity-40"
              >
                <Send className="h-3 w-3" />
                Send
              </button>
            )}
          </div>
        </div>
      </div>
  );

  if (expanded) {
    return (
      <div className="fixed inset-0 z-50 flex flex-col bg-[#06090e]/80 p-6 backdrop-blur-sm">
        {composerCard}
      </div>
    );
  }

  return <div className="@container bg-[#0d1117] px-4 pb-3.5 pt-1.5">{composerCard}</div>;
}
