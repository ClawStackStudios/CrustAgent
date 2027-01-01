import { useEffect, useMemo, useRef, useState } from 'react';
import {
  AlertTriangle, ArchiveRestore, ArrowDown, FolderPlus, KeyRound, Lock, Sparkles, Unlock, X,
} from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { SkillSummary } from '../../lib/types';
import {
  formatArtifactCommentsPrefix,
  useArtifactCommentsStore,
} from '../../state/useArtifactCommentsStore';
import { useArchiveStore } from '../../state/useArchiveStore';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { MarkdownView } from '../shared/MarkdownView';
import { ArtifactPushCard, extractPushArtifacts, type PushArtifactEntry } from './ArtifactPushCard';
import { CenterHeader } from './CenterHeader';
import { ComposerDock } from './ComposerDock';
import { MessageTurn } from './MessageTurn';
import { PermissionGateCard } from './PermissionGateCard';
import { AskQuestionCard } from './AskQuestionCard';
import { FirstRunCard } from '../onboarding/FirstRunCard';
import { EMPTY_QUESTIONS, useQuestionsStore } from '../../state/useQuestionsStore';
import { EMPTY_STEPS, useStepsStore } from '../../state/useStepsStore';
import { BackgroundTasksBadge } from './BackgroundTasksBadge';
import { GoalStatusBanner } from './GoalStatusBanner';
import { ReconstructionBanner } from './ReconstructionBanner';
import { StepChecklistCard } from './StepChecklistCard';
import { ThinkingAccordion } from './ThinkingAccordion';
import { TurnActivityAccordion } from './TurnActivityAccordion';

export function CenterPane() {
  const {
    workspaces, activeWorkspaceId, activeConversationId,
    setRightPanelOpen, addWorkspaceViaDialog, createNewChat,
  } = useWorkbenchStore();
  const archivedByWorkspace = useArchiveStore((s) => s.archivedByWorkspace);
  const restoreArchived = useArchiveStore((s) => s.restoreArchived);
  const isActiveArchived = Boolean(
    activeConversationId &&
      Object.values(archivedByWorkspace).some((list) =>
        list.some((item) => item.record.id === activeConversationId),
      ),
  );
  const { apiKeyStatus, models, settings, error: settingsError, openModal, selectModel, unlockVault } = useSettingsStore();
  const {
    detailsByConv, liveTurnsByConv, pendingGatesByConv, usageByConv, nudgeByConv,
    compactingByConv, errorByConv, dismissNudge, clearError, resolveGate, updateConversationRecord,
  } = useChatStreamStore();
  const setRightTab = useBrainPanelStore((s) => s.setActiveTab);
  const setRightMode = useBrainPanelStore((s) => s.setMode);

  const scrollRef = useRef<HTMLDivElement>(null);
  const [pinnedToBottom, setPinnedToBottom] = useState(true);
  const [skills, setSkills] = useState<SkillSummary[]>([]);

  useEffect(() => {
    if (!activeWorkspaceId) {
      setSkills([]);
      return;
    }
    void ipc
      .listWorkspaceSkills(activeWorkspaceId)
      .then(setSkills)
      .catch(() => setSkills([]));
  }, [activeWorkspaceId]);

  const activeWs = workspaces.find((w) => w.id === activeWorkspaceId) ?? null;
  const detail = activeConversationId ? detailsByConv[activeConversationId] : undefined;
  const liveTurn = activeConversationId ? liveTurnsByConv[activeConversationId] : undefined;
  const gates = activeConversationId ? pendingGatesByConv[activeConversationId] ?? [] : [];
  const questions =
    useQuestionsStore((s) => (activeConversationId ? s.pendingByConv[activeConversationId] : undefined)) ??
    EMPTY_QUESTIONS;
  const steps =
    useStepsStore((s) => (activeConversationId ? s.byConv[activeConversationId] : undefined)) ??
    EMPTY_STEPS;
  const usage = activeConversationId ? usageByConv[activeConversationId] ?? null : null;
  const nudge = activeConversationId ? nudgeByConv[activeConversationId] ?? null : null;
  const compactStage = activeConversationId ? compactingByConv[activeConversationId] ?? null : null;
  const turnErr = activeConversationId ? errorByConv[activeConversationId] ?? null : null;

  const selectedModelId =
    settings.default_model_id ?? detail?.conversation.model_id ?? models[0]?.id ?? '';

  const toolRunsByMsg = useMemo(() => {
    const map = new Map<string, typeof detail extends undefined ? never : NonNullable<typeof detail>['tool_runs']>();
    for (const tr of detail?.tool_runs ?? []) {
      const list = map.get(tr.message_id) ?? [];
      list.push(tr);
      map.set(tr.message_id, list);
    }
    return map;
  }, [detail?.tool_runs]);

  const pushArtifactsByMsg = useMemo(() => {
    const all = extractPushArtifacts(detail?.tool_runs ?? [], liveTurn?.tools);
    const map = new Map<string, PushArtifactEntry[]>();
    for (const entry of all) {
      const list = map.get(entry.messageId) ?? [];
      list.push(entry);
      map.set(entry.messageId, list);
    }
    return map;
  }, [detail?.tool_runs, liveTurn?.tools]);

  const openPushArtifactInPanel = async (entry?: PushArtifactEntry) => {
    setRightTab('artifacts');
    setRightPanelOpen(true);
    if (!activeConversationId) return;
    const store = useBrainPanelStore.getState();
    await store.loadArtifacts(activeConversationId, false);
    const list = useBrainPanelStore.getState().artifacts;
    const target = entry
      ? list.find((a) => (entry.artifactId && a.id === entry.artifactId) || a.filename.toLowerCase() === entry.filename.toLowerCase())
      : list.find((a) => a.filename.toLowerCase() === (liveTurn ? 'task_list.md' : 'walkthrough.md')) ??
        list.find((a) => a.filename.toLowerCase() === 'task_list.md') ??
        list[0];
    if (target) await store.selectArtifact(activeConversationId, target.id);
  };

  const scrollToBottom = (smooth = true) => {
    const el = scrollRef.current;
    if (!el) return;
    setPinnedToBottom(true);
    el.scrollTo({ top: el.scrollHeight, behavior: smooth ? 'smooth' : 'auto' });
  };

  useEffect(() => {
    setPinnedToBottom(true);
    const id = requestAnimationFrame(() => {
      const el = scrollRef.current;
      if (el) el.scrollTop = el.scrollHeight;
    });
    return () => cancelAnimationFrame(id);
  }, [activeConversationId, detail?.conversation.id]);

  useEffect(() => {
    const el = scrollRef.current;
    if (!el || !pinnedToBottom) return;
    el.scrollTop = el.scrollHeight;
  }, [detail?.messages.length, liveTurn?.text, liveTurn?.reasoning, liveTurn?.tools.length, gates.length, pinnedToBottom]);

  const showScrollDown = !pinnedToBottom && Boolean(detail?.messages.length || liveTurn);

  const handleSend = async (text: string) => {
    const trimmed = text.trim().toLowerCase();
    if (trimmed === 'artifact' || trimmed === '/artifact') {
      void openPushArtifactInPanel();
      return;
    }
    let convId = activeConversationId;
    if (!convId) {
      convId = await createNewChat(selectedModelId || null);
      if (!convId) return;
    }
    const pending = useArtifactCommentsStore.getState().commentsByConv[convId] ?? [];
    const payload = pending.length > 0 ? `${formatArtifactCommentsPrefix(pending)}${text}` : text;
    if (pending.length > 0) {
      useArtifactCommentsStore.getState().clearComments(convId);
    }
    const store = useChatStreamStore.getState();
    const optimisticId = store.appendOptimisticUserMessage(convId, payload);
    try {
      await ipc.sendMessage(convId, payload, selectedModelId || null);
    } catch (e) {
      if (optimisticId) {
        useChatStreamStore.getState().removeOptimisticMessage(convId, optimisticId);
      }
      useChatStreamStore.setState((s) => ({
        errorByConv: { ...s.errorByConv, [convId!]: { code: 'SEND_ERROR', message: formatIpcError(e), retryable: false } },
      }));
    }
  };

  const handleProceedPlan = async () => {
    if (!activeConversationId) return;
    try {
      const updated = await ipc.exitPlanMode(activeConversationId);
      updateConversationRecord(updated);
      await handleSend('Proceed with the approved plan.');
    } catch (e) {
      useChatStreamStore.setState((s) => ({
        errorByConv: {
          ...s.errorByConv,
          [activeConversationId]: { code: 'PLAN_ERROR', message: formatIpcError(e), retryable: false },
        },
      }));
    }
  };

  const handleSelectModel = (modelId: string) => {
    void selectModel(modelId, activeConversationId);
  };

  const handleCompact = () => {
    if (!activeConversationId) return;
    void ipc.compactConversation(activeConversationId).catch((e) => {
      useChatStreamStore.setState((s) => ({
        errorByConv: { ...s.errorByConv, [activeConversationId]: { code: 'COMPACT_ERROR', message: formatIpcError(e), retryable: false } },
      }));
    });
  };

  const [vaultPassInput, setVaultPassInput] = useState('');
  const [unlockingVault, setUnlockingVault] = useState(false);

  const vaultLocked = Boolean(apiKeyStatus?.configured && apiKeyStatus.locked);
  const needsKey = !apiKeyStatus?.configured;
  const usingFallbackVault = apiKeyStatus != null && !apiKeyStatus.os_keyring_available;
  const needsWorkspace = !activeWs;
  const composerDisabled = vaultLocked || needsKey || needsWorkspace;

  const handleQuickUnlock = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!vaultPassInput || unlockingVault) return;
    setUnlockingVault(true);
    try {
      await unlockVault(vaultPassInput);
    } finally {
      setVaultPassInput('');
      setUnlockingVault(false);
    }
  };

  return (
    <main className="flex min-w-0 flex-1 flex-col bg-[#0d1117]">
      <CenterHeader
        projectName={activeWs?.name ?? null}
        conversationTitle={detail?.conversation.title ?? null}
        conversationId={activeConversationId}
        onCompact={handleCompact}
      />

      {/* Scrollable conversation / onboarding area */}
      <div className="relative flex min-h-0 flex-1 flex-col">
        <div
          ref={scrollRef}
          onScroll={(e) => {
            const el = e.currentTarget;
            setPinnedToBottom(el.scrollHeight - el.scrollTop - el.clientHeight < 48);
          }}
          className="min-h-0 flex-1 overflow-y-auto px-4 py-5"
        >
        <div className="mx-auto max-w-3xl space-y-5">
          {/* Deterministic zero-context onboarding & vault unlock states */}
          {vaultLocked ? (
            apiKeyStatus?.backend === 'encrypted_vault_passphrase' ? (
              <div className="mx-auto mt-16 max-w-md rounded-xl border border-amber-500/30 bg-[#131820] p-6 text-center shadow-lg">
                <div className="mx-auto mb-3 flex h-10 w-10 items-center justify-center rounded-xl border border-amber-500/30 bg-amber-500/10">
                  <Lock className="h-5 w-5 text-amber-400" />
                </div>
                <h2 className="text-sm font-semibold text-slate-100">Unlock Encrypted Vault</h2>
                <p className="mt-2 text-xs leading-relaxed text-slate-400">
                  Your OpenRouter API key is encrypted at rest in{' '}
                  <code className="font-mono text-slate-300">~/.crustagent/vault.enc</code>{' '}
                  (Argon2id + AES-256-GCM). Enter your passphrase to unlock for this session.
                </p>
                {settingsError && (
                  <p className="mt-2 rounded-md border border-red-500/30 bg-red-500/10 px-2.5 py-1.5 text-[11px] text-red-300">
                    {settingsError}
                  </p>
                )}
                <form onSubmit={(e) => void handleQuickUnlock(e)} className="mt-4 flex gap-2">
                  <input
                    type="password"
                    value={vaultPassInput}
                    onChange={(e) => setVaultPassInput(e.target.value)}
                    placeholder="Vault passphrase..."
                    autoComplete="off"
                    spellCheck={false}
                    className="flex-1 rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-2 text-xs text-slate-100 placeholder:text-slate-500 focus:border-amber-400 focus:outline-none"
                  />
                  <button
                    type="submit"
                    disabled={unlockingVault || !vaultPassInput}
                    className="inline-flex items-center gap-1.5 rounded-lg bg-amber-400 px-3.5 py-2 text-xs font-semibold text-slate-950 transition hover:bg-amber-300 disabled:opacity-40"
                  >
                    <Unlock className="h-3.5 w-3.5" />
                    {unlockingVault ? 'Unlocking...' : 'Unlock'}
                  </button>
                </form>
                <button
                  type="button"
                  onClick={() => openModal('openrouter')}
                  className="mt-3 text-[11px] text-slate-400 underline-offset-2 hover:text-slate-200 hover:underline"
                >
                  Manage vault or rotate key in Settings
                </button>
              </div>
            ) : (
              <OnboardingCard
                icon={<AlertTriangle className="h-5 w-5 text-amber-400" />}
                title="Encrypted Vault Needs Attention"
                body={apiKeyStatus?.diagnostic ?? 'Could not decrypt ~/.crustagent/vault.enc. Open Settings to re-enter your API key.'}
                ctaLabel="Open Settings"
                onCta={() => openModal('openrouter')}
              />
            )
          ) : needsKey ? (
            <OnboardingCard
              icon={<KeyRound className="h-5 w-5 text-sky-400" />}
              title={
                usingFallbackVault
                  ? 'Connect OpenRouter (Encrypted Local Vault)'
                  : 'Connect OpenRouter to Begin'
              }
              body={
                usingFallbackVault
                  ? 'No OS keyring detected (webtop / proot). Save your OpenRouter API key in CrustAgent’s AES-256-GCM encrypted vault using either Passphrase-Locked or Auto-Unlocked mode.'
                  : 'Your OpenRouter API key is stored natively in your OS Keyring inside the Rust backend and never enters WebView storage or logs.'
              }
              ctaLabel={usingFallbackVault ? 'Configure Encrypted Vault' : 'Configure API Key'}
              onCta={() => openModal('openrouter')}
            />
          ) : needsWorkspace ? (
            <OnboardingCard
              icon={<FolderPlus className="h-5 w-5 text-sky-400" />}
              title="Add Your First Workspace or Git Worktree"
              body="CrustAgent strictly confines file tools to your active workspace and explicitly approved external directories."
              ctaLabel="Add Project Folder"
              onCta={() => void addWorkspaceViaDialog()}
            />
          ) : (
            <>
              {(detail?.messages.length ?? 0) === 0 && !liveTurn && (
                <FirstRunCard
                  workspaceName={activeWs.name}
                  selectedModelId={selectedModelId}
                  onStartInterview={() => void handleSend('/interview')}
                />
              )}

              {detail?.messages.map((m) => (
                <div key={m.id} className="space-y-3">
                  <MessageTurn
                    message={m}
                    toolRuns={toolRunsByMsg.get(m.id) ?? []}
                    isCompactionBoundary={detail.latest_checkpoint?.up_to_message_id === m.id}
                    onReview={() => {
                      setRightMode('review');
                      setRightPanelOpen(true);
                    }}
                  />
                  {(pushArtifactsByMsg.get(m.id) ?? []).map((pa) => (
                    <ArtifactPushCard
                      key={pa.key}
                      entry={pa}
                      isPlanAwaitingProceed={detail.conversation.plan_mode === 'awaiting_proceed'}
                      onOpenInPanel={(e) => void openPushArtifactInPanel(e)}
                      onProceed={() => void handleProceedPlan()}
                    />
                  ))}
                </div>
              ))}

              {/* Live step checklist card (persists inside its own MessageTurn once complete) */}
              {liveTurn && steps.length > 0 && (
                <StepChecklistCard steps={steps} isStreaming />
              )}

              {/* Active streaming turn (isolated hot render path) */}
              {liveTurn && (
                <div className="space-y-3">
                  {liveTurn.reasoning && (
                    <ThinkingAccordion reasoning={liveTurn.reasoning} isStreaming />
                  )}
                  {liveTurn.tools.length > 0 && (
                    <TurnActivityAccordion
                      isStreaming
                      tools={liveTurn.tools.map((t) => ({
                        id: t.toolRunId,
                        toolName: t.toolName,
                        toolSummary: t.status === 'running' ? t.toolAction : t.toolSummary,
                        status: t.status,
                        argsJson: t.argsPreview,
                        resultJson: t.resultJson,
                        liveOutput: t.outputStream,
                        durationMs: t.durationMs,
                      }))}
                    />
                  )}
                  {liveTurn.text && <MarkdownView content={liveTurn.text} isStreaming />}
                  {(pushArtifactsByMsg.get('live') ?? []).map((pa) => (
                    <ArtifactPushCard key={pa.key} entry={pa} onOpenInPanel={(e) => void openPushArtifactInPanel(e)} />
                  ))}
                </div>
              )}

              <BackgroundTasksBadge conversationId={activeConversationId} />

              {/* Inline Permission Gate cards */}
              {gates.map((g) => (
                <PermissionGateCard
                  key={g.gate_id}
                  gate={g}
                  onResolve={(gid, dec) => resolveGate(activeConversationId!, gid, dec)}
                />
              ))}

              {/* Interactive ask_question clarification cards */}
              {questions.map((q) => (
                <AskQuestionCard
                  key={q.question_id}
                  snapshot={q}
                  onResolve={async (qid, res) => {
                    await ipc.resolveQuestion(qid, res);
                  }}
                />
              ))}

              {/* Ephemeral Nudge Banner */}
              {nudge && activeConversationId && (
                <div className="flex items-center justify-between rounded-lg border border-violet-400/35 bg-violet-500/10 px-3.5 py-2 text-xs text-violet-200">
                  <div className="flex items-center gap-2">
                    <Sparkles className="h-3.5 w-3.5 text-violet-400" />
                    <span>
                      Nudge triggered: <strong>{nudge.summary}</strong> (ephemeral)
                    </span>
                  </div>
                  <button
                    type="button"
                    onClick={() => dismissNudge(activeConversationId)}
                    className="rounded p-0.5 text-violet-300 hover:bg-violet-500/20"
                  >
                    <X className="h-3.5 w-3.5" />
                  </button>
                </div>
              )}

              {/* Compaction progress cue */}
              {compactStage && (
                <div className="rounded-lg border border-sky-400/30 bg-sky-500/10 px-3.5 py-2 text-xs text-sky-200">
                  Compacting conversation:{' '}
                  <strong>
                    {compactStage === 'story_flush'
                      ? 'Flushing state to myStory.md...'
                      : 'Summarizing checkpoint...'}
                  </strong>
                </div>
              )}

              {/* Redacted error banner */}
              {turnErr && activeConversationId && (
                <div className="flex items-start justify-between gap-2 rounded-lg border border-red-500/40 bg-red-500/10 px-3.5 py-2.5 text-xs text-red-200">
                  <div>
                    <span className="font-mono font-semibold text-red-300">[{turnErr.code}]</span>{' '}
                    {turnErr.message}
                  </div>
                  <button
                    type="button"
                    onClick={() => clearError(activeConversationId)}
                    className="rounded p-0.5 text-red-300 hover:bg-red-500/20"
                  >
                    <X className="h-3.5 w-3.5" />
                  </button>
                </div>
              )}
            </>
          )}
        </div>
        </div>
        {showScrollDown && (
          <button
            type="button"
            onClick={() => scrollToBottom(true)}
            title="Scroll to bottom"
            aria-label="Scroll to bottom"
            className="absolute bottom-4 right-5 z-20 flex h-8 w-8 items-center justify-center rounded-full border border-[#303846] bg-[#161c26]/95 text-slate-200 shadow-lg backdrop-blur transition hover:border-sky-400/50 hover:bg-[#1e2633] hover:text-sky-300"
          >
            <ArrowDown className="h-4 w-4" />
          </button>
        )}
      </div>

      {detail && activeConversationId && (
        <div className="mx-auto flex max-h-40 w-full max-w-3xl shrink-0 flex-col gap-1.5 overflow-y-auto px-4 pt-1">
          <GoalStatusBanner
            goalStatus={detail.conversation.goal_status ?? 'inactive'}
            goalPrompt={detail.conversation.goal_prompt ?? null}
            goalContinuations={detail.conversation.goal_continuations ?? 0}
            maxContinuations={settings?.max_goal_continuations ?? 25}
            goalStartedAt={detail.conversation.goal_started_at ?? null}
            planMode={detail.conversation.plan_mode ?? 'inactive'}
            onResumeGoal={() => {
              void ipc.resumeGoal(activeConversationId).then(updateConversationRecord);
            }}
            onContinueExtra={() => {
              void ipc.resumeGoal(activeConversationId, 25).then(updateConversationRecord);
            }}
            onCancelGoal={() => {
              void ipc.cancelGoal(activeConversationId).then(updateConversationRecord);
            }}
            onProceedPlan={() => {
              void handleProceedPlan();
            }}
            onCancelPlan={() => {
              void ipc.exitPlanMode(activeConversationId).then(updateConversationRecord);
            }}
          />
          <ReconstructionBanner
            sessionMode={detail.conversation.session_mode}
            sessionIntent={detail.conversation.session_intent}
            onRelease={() => {
              void ipc
                .releaseReconstructionMode(activeConversationId)
                .then(updateConversationRecord);
            }}
          />
        </div>
      )}

      {isActiveArchived && activeConversationId ? (
        <div className="mx-auto w-full max-w-3xl shrink-0 px-4 pb-4 pt-2">
          <div className="flex items-center justify-between gap-3 rounded-2xl border border-[#262c36] bg-[#131820] px-4 py-3 text-xs text-slate-300">
            <span>Restore chat to continue conversation</span>
            <button
              type="button"
              onClick={() => void restoreArchived(activeConversationId)}
              className="inline-flex shrink-0 items-center gap-1.5 rounded-full bg-sky-500/20 px-3.5 py-1.5 text-xs font-medium text-sky-200 transition hover:bg-sky-500/30"
            >
              <ArchiveRestore className="h-3.5 w-3.5" />
              <span>Restore</span>
            </button>
          </div>
        </div>
      ) : (
        <ComposerDock
          disabled={composerDisabled}
          isStreaming={Boolean(liveTurn)}
          isCompacting={Boolean(compactStage)}
          models={models}
          skills={skills}
          selectedModelId={selectedModelId}
          usage={usage}
          compactionThresholdPct={settings.compaction_threshold_pct}
          reasoningEffort={detail?.conversation.reasoning_effort ?? 'low'}
          onChangeReasoningEffort={(effort) => {
            if (!activeConversationId) return;
            void ipc
              .setConversationReasoningEffort(activeConversationId, effort)
              .then(updateConversationRecord)
              .catch((e) => {
                useChatStreamStore.setState((s) => ({
                  errorByConv: {
                    ...s.errorByConv,
                    [activeConversationId]: {
                      code: 'REASONING_EFFORT_ERROR',
                      message: formatIpcError(e),
                      retryable: false,
                    },
                  },
                }));
              });
          }}
          onSelectModel={handleSelectModel}
          onSend={handleSend}
          onCancel={() => {
            if (activeConversationId) void ipc.cancelTurn(activeConversationId);
          }}
          onCompact={handleCompact}
        />
      )}
    </main>
  );
}

function OnboardingCard({ icon, title, body, ctaLabel, onCta }: {
  icon: React.ReactNode; title: string; body: string; ctaLabel: string; onCta: () => void;
}) {
  return (
    <div className="mx-auto mt-16 max-w-md rounded-xl border border-[#262c36] bg-[#131820] p-6 text-center shadow-lg">
      <div className="mx-auto mb-3 flex h-10 w-10 items-center justify-center rounded-xl border border-[#262c36] bg-[#0d1117]">
        {icon}
      </div>
      <h2 className="text-sm font-semibold text-slate-100">{title}</h2>
      <p className="mt-2 text-xs leading-relaxed text-slate-400">{body}</p>
      <button
        type="button"
        onClick={onCta}
        className="mt-4 rounded-lg bg-sky-400 px-4 py-2 text-xs font-semibold text-slate-950 transition hover:bg-sky-300"
      >
        {ctaLabel}
      </button>
    </div>
  );
}
