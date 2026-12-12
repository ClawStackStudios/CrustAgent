import { useEffect, useMemo, useState } from 'react';
import { Brain, CheckCircle2, Circle, Clock, ExternalLink, LayoutList, ListChecks, Target } from 'lucide-react';
import { ipc } from '../../lib/ipc';
import type { GoalStatus, PlanMode, SessionMode } from '../../lib/types';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { StatusPill } from '../shared/StatusPill';

interface ChecklistItem {
  state: 'done' | 'active' | 'todo';
  label: string;
}

function parseChecklist(md: string): ChecklistItem[] {
  const items: ChecklistItem[] = [];
  for (const line of md.split('\n')) {
    const m = line.match(/^\s*[-*]\s+\[([ xX/])\]\s+(.+)$/);
    if (!m) continue;
    const mark = m[1];
    const state = mark === 'x' || mark === 'X' ? 'done' : mark === '/' ? 'active' : 'todo';
    items.push({ state, label: m[2].trim() });
  }
  return items;
}

function formatElapsed(startedAt: string | null | undefined, nowMs: number): string {
  if (!startedAt) return '0m00s';
  const start = Date.parse(startedAt);
  if (Number.isNaN(start)) return '0m00s';
  const secs = Math.max(0, Math.floor((nowMs - start) / 1000));
  return `${Math.floor(secs / 60)}m${(secs % 60).toString().padStart(2, '0')}s`;
}

function formatTokens(n: number): string {
  return n >= 1000 ? `${(n / 1000).toFixed(1)}k` : String(n);
}

const SESSION_TONE: Record<SessionMode, 'slate' | 'amber' | 'cyan'> = {
  normal: 'slate',
  reconstruction_locked: 'amber',
  reconstruction_awaiting_confirm: 'cyan',
};

const PLAN_TONE: Record<PlanMode, 'slate' | 'cyan' | 'emerald'> = {
  inactive: 'slate',
  locked: 'cyan',
  awaiting_proceed: 'emerald',
};

const GOAL_TONE: Record<GoalStatus, 'slate' | 'violet' | 'amber' | 'emerald' | 'red'> = {
  inactive: 'slate',
  active: 'violet',
  paused: 'amber',
  completed: 'emerald',
  cancelled: 'red',
};

export function OverviewView() {
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const detail = useChatStreamStore((s) => (activeConvId ? s.detailsByConv[activeConvId] : undefined));
  const usage = useChatStreamStore((s) => (activeConvId ? s.usageByConv[activeConvId] : undefined));
  const maxCont = useSettingsStore((s) => s.settings.max_goal_continuations ?? 25);
  const artifacts = useBrainPanelStore((s) => (activeConvId ? s.artifactsByConv[activeConvId] ?? [] : []));
  const selectArtifact = useBrainPanelStore((s) => s.selectArtifact);
  const setMode = useBrainPanelStore((s) => s.setMode);

  const [taskMd, setTaskMd] = useState<string>('');
  const [storyMd, setStoryMd] = useState<string | null>(null);
  const [nowMs, setNowMs] = useState(() => Date.now());

  const conv = detail?.conversation;
  const goalStatus: GoalStatus = conv?.goal_status ?? 'inactive';
  const planMode: PlanMode = conv?.plan_mode ?? 'inactive';
  const sessionMode: SessionMode = conv?.session_mode ?? 'normal';

  const taskArtifact = useMemo(
    () => artifacts.find((a) => a.artifact_kind === 'task_list' || a.filename.toLowerCase() === 'task_list.md'),
    [artifacts],
  );

  useEffect(() => {
    if (goalStatus !== 'active') return;
    const id = window.setInterval(() => setNowMs(Date.now()), 1000);
    return () => window.clearInterval(id);
  }, [goalStatus]);

  useEffect(() => {
    let cancelled = false;
    if (!activeConvId) {
      setStoryMd(null);
      return;
    }
    void ipc.getSessionStory(activeConvId).then((md) => {
      if (!cancelled) setStoryMd(md);
    }).catch(() => {
      if (!cancelled) setStoryMd(null);
    });
    return () => { cancelled = true; };
  }, [activeConvId, detail?.messages.length]);

  useEffect(() => {
    let cancelled = false;
    if (!activeConvId || !taskArtifact) {
      setTaskMd('');
      return;
    }
    void ipc.readArtifact(activeConvId, taskArtifact.id).then((payload) => {
      if (!cancelled) setTaskMd(payload.content);
    }).catch(() => {
      if (!cancelled) setTaskMd('');
    });
    return () => { cancelled = true; };
  }, [activeConvId, taskArtifact?.id, taskArtifact?.updated_at]);

  const checklist = useMemo(() => parseChecklist(taskMd), [taskMd]);

  if (!activeConvId) {
    return (
      <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-slate-500">
        <LayoutList className="mb-2 h-6 w-6 text-slate-600" />
        <p>Select or start a conversation to inspect session overview.</p>
      </div>
    );
  }
  const doneCount = checklist.filter((i) => i.state === 'done').length;
  const taskPct = checklist.length > 0 ? Math.round((doneCount / checklist.length) * 100) : 0;

  const totalTokens = usage?.totalTokens ?? 0;
  const contextLimit = usage?.contextLimit ?? detail?.context_limit ?? 128_000;
  const usagePct = contextLimit > 0 ? Math.min(100, Math.round((totalTokens / contextLimit) * 100)) : 0;
  const barTone = usagePct >= 85 ? 'bg-red-400' : usagePct >= 65 ? 'bg-amber-400' : 'bg-emerald-400';

  return (
    <div className="h-full space-y-3 overflow-y-auto p-3.5 text-xs">
      {/* Mode Badges */}
      <section className="rounded-lg border border-[#262c36] bg-[#0d1117]/70 p-3">
        <div className="mb-2 text-[11px] font-semibold uppercase tracking-wider text-slate-400">Session Modes</div>
        <div className="flex flex-wrap gap-1.5">
          <StatusPill tone={SESSION_TONE[sessionMode]}>session: {sessionMode}</StatusPill>
          <StatusPill tone={PLAN_TONE[planMode]}>plan: {planMode}</StatusPill>
          <StatusPill tone={GOAL_TONE[goalStatus]}>goal: {goalStatus}</StatusPill>
        </div>
      </section>

      {/* Active /goal */}
      <section className="rounded-lg border border-[#262c36] bg-[#0d1117]/70 p-3">
        <div className="mb-1.5 flex items-center justify-between">
          <span className="inline-flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
            <Target className="h-3.5 w-3.5 text-violet-400" /> /goal Status
          </span>
          {goalStatus !== 'inactive' && (
            <span className="font-mono text-[11px] text-slate-300">
              {conv?.goal_continuations ?? 0}/{maxCont} · {formatElapsed(conv?.goal_started_at, nowMs)}
            </span>
          )}
        </div>
        {goalStatus === 'inactive' ? (
          <p className="text-[11px] text-slate-500">No active /goal loop in this conversation.</p>
        ) : (
          <p className="line-clamp-2 text-xs text-slate-200">{conv?.goal_prompt ?? 'Autonomous completion loop'}</p>
        )}
      </section>

      {/* task_list.md progress */}
      <section className="rounded-lg border border-[#262c36] bg-[#0d1117]/70 p-3">
        <div className="mb-2 flex items-center justify-between">
          <span className="inline-flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
            <ListChecks className="h-3.5 w-3.5 text-emerald-400" /> Task List
          </span>
          {taskArtifact && (
            <button
              type="button"
              onClick={() => { void selectArtifact(activeConvId, taskArtifact.id); setMode('artifact'); }}
              className="inline-flex items-center gap-1 text-[11px] text-sky-400 hover:text-sky-300"
            >
              Open <ExternalLink className="h-3 w-3" />
            </button>
          )}
        </div>
        {checklist.length === 0 ? (
          <p className="text-[11px] text-slate-500">No task_list.md checklist items yet.</p>
        ) : (
          <>
            <div className="mb-2 flex items-center gap-2">
              <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-[#212835]">
                <div className="h-full bg-emerald-400 transition-all" style={{ width: `${taskPct}%` }} />
              </div>
              <span className="font-mono text-[11px] text-slate-300">{doneCount}/{checklist.length}</span>
            </div>
            <ul className="max-h-36 space-y-1 overflow-y-auto">
              {checklist.slice(0, 8).map((item, idx) => (
                <li key={idx} className="flex items-center gap-1.5 text-[11px] text-slate-300">
                  {item.state === 'done' ? (
                    <CheckCircle2 className="h-3 w-3 shrink-0 text-emerald-400" />
                  ) : item.state === 'active' ? (
                    <Clock className="h-3 w-3 shrink-0 text-amber-400" />
                  ) : (
                    <Circle className="h-3 w-3 shrink-0 text-slate-600" />
                  )}
                  <span className={`truncate ${item.state === 'done' ? 'text-slate-500 line-through' : ''}`}>{item.label}</span>
                </li>
              ))}
            </ul>
          </>
        )}
      </section>

      {/* Context Token Gauge */}
      <section className="rounded-lg border border-[#262c36] bg-[#0d1117]/70 p-3">
        <div className="mb-1.5 flex items-center justify-between text-[11px]">
          <span className="font-semibold uppercase tracking-wider text-slate-400">Context Budget</span>
          <span className="font-mono text-slate-300">
            {formatTokens(totalTokens)} / {formatTokens(contextLimit)} ({usagePct}%){usage?.isEstimate ? ' est.' : ''}
          </span>
        </div>
        <div className="h-1.5 w-full overflow-hidden rounded-full bg-[#212835]">
          <div className={`h-full transition-all ${barTone}`} style={{ width: `${usagePct}%` }} />
        </div>
      </section>

      {/* story.md Preview */}
      <section className="rounded-lg border border-[#262c36] bg-[#0d1117]/70 p-3">
        <div className="mb-2 flex items-center justify-between">
          <span className="inline-flex items-center gap-1.5 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
            <Brain className="h-3.5 w-3.5 text-sky-400" /> Session story.md
          </span>
          <button type="button" onClick={() => setMode('brain')} className="text-[11px] text-sky-400 hover:text-sky-300">
            Inspect Brain
          </button>
        </div>
        {storyMd ? (
          <pre className="max-h-48 overflow-y-auto whitespace-pre-wrap font-mono text-[11px] leading-relaxed text-slate-300">
            {storyMd}
          </pre>
        ) : (
          <p className="text-[11px] text-slate-500">No session story entries recorded yet.</p>
        )}
      </section>
    </div>
  );
}
