import { useEffect, useMemo, useState } from 'react';
import {
  Check,
  CheckCircle2,
  ChevronDown,
  Circle,
  Clock,
  ExternalLink,
  FileText,
  LayoutList,
  RefreshCw,
} from 'lucide-react';
import { ipc } from '../../lib/ipc';
import type { ArtifactRecord, GitDiffFile, GoalStatus, PlanMode, SessionMode, WorkspaceGitDiff } from '../../lib/types';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { type LiveToolCard, useChatStreamStore } from '../../state/useChatStreamStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { StatusPill } from '../shared/StatusPill';
import { CollapsibleSection } from './CollapsibleSection';
import { SessionHooksSection } from './SessionHooksSection';
import { SessionTerminalsAndSkills } from './SessionTerminalsAndSkills';

const EMPTY_ARTIFACTS: ArtifactRecord[] = [];
const EMPTY_DIFF_FILES: GitDiffFile[] = [];
const EMPTY_LIVE_TOOLS: LiveToolCard[] = [];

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

function splitPath(fullPath: string): { name: string; dir: string } {
  const idx = fullPath.lastIndexOf('/');
  if (idx < 0) return { name: fullPath, dir: '' };
  return { name: fullPath.slice(idx + 1), dir: fullPath.slice(0, idx) };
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

const FILE_STATUS_COLOR: Record<string, string> = {
  M: 'text-amber-300',
  A: 'text-emerald-300',
  D: 'text-rose-300',
  R: 'text-sky-300',
  U: 'text-orange-300',
  '?': 'text-violet-300',
};

export function OverviewView() {
  const activeConvId = useWorkbenchStore((s) => s.activeConversationId);
  const activeWorkspaceId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const detail = useChatStreamStore((s) => (activeConvId ? s.detailsByConv[activeConvId] : undefined));
  const liveTools = useChatStreamStore((s) => (activeConvId ? s.liveTurnsByConv[activeConvId]?.tools : undefined)) ?? EMPTY_LIVE_TOOLS;
  const usage = useChatStreamStore((s) => (activeConvId ? s.usageByConv[activeConvId] : undefined));
  const maxCont = useSettingsStore((s) => s.settings.max_goal_continuations ?? 25);

  const artifacts = useBrainPanelStore((s) => (activeConvId ? s.artifactsByConv[activeConvId] : undefined)) ?? EMPTY_ARTIFACTS;
  const agentEdits = useBrainPanelStore((s) => (activeConvId ? s.agentEditsByConv[activeConvId] : undefined)) ?? EMPTY_DIFF_FILES;
  const diffSource = useBrainPanelStore((s) => s.diffSource);
  const setDiffSource = useBrainPanelStore((s) => s.setDiffSource);
  const loadAgentEdits = useBrainPanelStore((s) => s.loadAgentEdits);
  const sectionOpen = useBrainPanelStore((s) => s.sectionOpen);
  const toggleSection = useBrainPanelStore((s) => s.toggleSection);
  const selectArtifact = useBrainPanelStore((s) => s.selectArtifact);
  const setMode = useBrainPanelStore((s) => s.setMode);
  const openDiffFile = useBrainPanelStore((s) => s.openDiffFile);

  const [taskMd, setTaskMd] = useState<string>('');
  const [storyMd, setStoryMd] = useState<string | null>(null);
  const [gitDiff, setGitDiff] = useState<WorkspaceGitDiff | null>(null);
  const [diffLoading, setDiffLoading] = useState(false);
  const [filterMenuOpen, setFilterMenuOpen] = useState(false);
  const [showAllFiles, setShowAllFiles] = useState(false);
  const [nowMs, setNowMs] = useState(() => Date.now());

  const conv = detail?.conversation;
  const goalStatus: GoalStatus = conv?.goal_status ?? 'inactive';
  const planMode: PlanMode = conv?.plan_mode ?? 'inactive';
  const sessionMode: SessionMode = conv?.session_mode ?? 'normal';

  const isOpen = (id: string, defaultVal: boolean) => sectionOpen[id] ?? defaultVal;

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

  useEffect(() => {
    let cancelled = false;
    if (!activeWorkspaceId) {
      setGitDiff(null);
      return;
    }
    setDiffLoading(true);
    void ipc.getWorkspaceGitDiff(activeWorkspaceId).then((res) => {
      if (!cancelled) setGitDiff(res);
    }).catch(() => {
      if (!cancelled) setGitDiff(null);
    }).finally(() => {
      if (!cancelled) setDiffLoading(false);
    });
    return () => { cancelled = true; };
  }, [activeWorkspaceId, detail?.messages.length]);

  useEffect(() => {
    if (!activeConvId) return;
    void loadAgentEdits(activeConvId);
  }, [activeConvId, detail?.messages.length, loadAgentEdits]);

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

  const uncommittedFiles = gitDiff?.is_git_repo ? gitDiff.files : [];
  const displayedFiles = diffSource === 'uncommitted' ? uncommittedFiles : agentEdits;
  const visibleFiles = showAllFiles ? displayedFiles : displayedFiles.slice(0, 5);
  const addTotal =
    diffSource === 'uncommitted'
      ? gitDiff?.total_additions ?? 0
      : agentEdits.reduce((sum, f) => sum + f.additions, 0);
  const delTotal =
    diffSource === 'uncommitted'
      ? gitDiff?.total_deletions ?? 0
      : agentEdits.reduce((sum, f) => sum + f.deletions, 0);

  return (
    <div className="h-full overflow-y-auto px-3.5 py-2 text-xs">
      {/* 1. Session Modes & /goal */}
      <CollapsibleSection
        title="Session & /goal"
        open={isOpen('modes', goalStatus !== 'inactive')}
        onToggle={() => toggleSection('modes', goalStatus !== 'inactive')}
        summary={
          <span className="font-mono text-[11px] text-slate-400">
            {sessionMode} · {goalStatus === 'inactive' ? 'no /goal' : `${goalStatus} ${conv?.goal_continuations ?? 0}/${maxCont}`}
          </span>
        }
      >
        <div className="space-y-2">
          <div className="flex flex-wrap gap-1.5">
            <StatusPill tone={SESSION_TONE[sessionMode]}>session: {sessionMode}</StatusPill>
            <StatusPill tone={PLAN_TONE[planMode]}>plan: {planMode}</StatusPill>
            <StatusPill tone={GOAL_TONE[goalStatus]}>goal: {goalStatus}</StatusPill>
          </div>
          {goalStatus !== 'inactive' ? (
            <div className="rounded bg-[#131820] px-2.5 py-2 text-[11px] text-slate-200">
              <div className="mb-1 flex items-center justify-between font-mono text-[10px] text-slate-400">
                <span>Iterations: {conv?.goal_continuations ?? 0}/{maxCont}</span>
                <span>{formatElapsed(conv?.goal_started_at, nowMs)}</span>
              </div>
              <p className="line-clamp-2">{conv?.goal_prompt ?? 'Autonomous completion loop'}</p>
            </div>
          ) : (
            <p className="text-[11px] text-slate-500">No active /goal loop in this conversation.</p>
          )}
        </div>
      </CollapsibleSection>

      {/* 2. Task List */}
      <CollapsibleSection
        title="Task List"
        count={checklist.length}
        open={isOpen('tasks', true)}
        onToggle={() => toggleSection('tasks', true)}
        headerExtra={
          taskArtifact && (
            <button
              type="button"
              onClick={() => { void selectArtifact(activeConvId, taskArtifact.id); setMode('artifact'); }}
              className="inline-flex items-center gap-0.5 text-[11px] text-sky-400 hover:text-sky-300"
            >
              Open <ExternalLink className="h-3 w-3" />
            </button>
          )
        }
        summary={
          checklist.length > 0 && (
            <span className="font-mono text-[11px] text-slate-400">{doneCount}/{checklist.length}</span>
          )
        }
      >
        {checklist.length === 0 ? (
          <p className="text-[11px] text-slate-500">No task_list.md checklist items yet.</p>
        ) : (
          <>
            <div className="mb-2 h-1 w-full overflow-hidden rounded-full bg-[#212835]">
              <div className="h-full bg-emerald-400 transition-all" style={{ width: `${taskPct}%` }} />
            </div>
            <ul className="max-h-40 space-y-1 overflow-y-auto">
              {checklist.slice(0, 8).map((item, idx) => (
                <li key={idx} className="flex items-center gap-1.5 text-[11px] text-slate-300">
                  {item.state === 'done' ? (
                    <CheckCircle2 className="h-3 w-3 shrink-0 text-emerald-400" />
                  ) : item.state === 'active' ? (
                    <Clock className="h-3 w-3 shrink-0 text-amber-400" />
                  ) : (
                    <Circle className="h-3 w-3 shrink-0 text-slate-600" />
                  )}
                  <span className={`truncate ${item.state === 'done' ? 'text-slate-500 line-through' : ''}`}>
                    {item.label}
                  </span>
                </li>
              ))}
            </ul>
          </>
        )}
      </CollapsibleSection>

      {/* 3. Context Budget */}
      <CollapsibleSection
        title="Context Budget"
        open={isOpen('context', false)}
        onToggle={() => toggleSection('context', false)}
        summary={
          <span className="font-mono text-[11px] text-slate-300">
            {formatTokens(totalTokens)} / {formatTokens(contextLimit)} ({usagePct}%){usage?.isEstimate ? ' est.' : ''}
          </span>
        }
      >
        <div className="h-1.5 w-full overflow-hidden rounded-full bg-[#212835]">
          <div className={`h-full transition-all ${barTone}`} style={{ width: `${usagePct}%` }} />
        </div>
      </CollapsibleSection>

      {/* 4. Files Changed (Uncommitted / Agent Edits) */}
      <CollapsibleSection
        title="Files Changed"
        count={displayedFiles.length}
        open={isOpen('files', true)}
        onToggle={() => toggleSection('files', true)}
        headerExtra={
          <div className="relative">
            <button
              type="button"
              onClick={() => setFilterMenuOpen((v) => !v)}
              className="inline-flex items-center gap-1 rounded border border-[#2a313d] bg-[#161b22] px-2 py-0.5 text-[11px] text-slate-200 transition hover:bg-[#1f2630]"
            >
              <span>{diffSource === 'uncommitted' ? 'Uncommitted' : 'Agent Edits'}</span>
              <ChevronDown className="h-3 w-3 text-slate-400" />
            </button>
            {filterMenuOpen && (
              <div className="absolute left-0 top-full z-20 mt-1 w-60 rounded-lg border border-[#2d3543] bg-[#161b22] p-1 shadow-xl">
                <button
                  type="button"
                  onClick={() => { setDiffSource('uncommitted'); setShowAllFiles(false); setFilterMenuOpen(false); }}
                  className="flex w-full items-start justify-between gap-2 rounded px-2.5 py-1.5 text-left hover:bg-[#212835]"
                >
                  <div>
                    <div className="text-[11px] font-medium text-slate-100">Uncommitted</div>
                    <div className="text-[10px] text-slate-400">Staged index changes and working tree changes</div>
                  </div>
                  {diffSource === 'uncommitted' && <Check className="mt-0.5 h-3.5 w-3.5 shrink-0 text-slate-200" />}
                </button>
                <button
                  type="button"
                  onClick={() => { setDiffSource('agent_edits'); setShowAllFiles(false); setFilterMenuOpen(false); }}
                  className="flex w-full items-start justify-between gap-2 rounded px-2.5 py-1.5 text-left hover:bg-[#212835]"
                >
                  <div>
                    <div className="text-[11px] font-medium text-slate-100">Agent Edits</div>
                    <div className="text-[10px] text-slate-400">Files modified by the agent in this conversation</div>
                  </div>
                  {diffSource === 'agent_edits' && <Check className="mt-0.5 h-3.5 w-3.5 shrink-0 text-slate-200" />}
                </button>
              </div>
            )}
          </div>
        }
        summary={
          diffLoading && diffSource === 'uncommitted' ? (
            <RefreshCw className="h-3 w-3 animate-spin text-slate-500" />
          ) : displayedFiles.length > 0 ? (
            <span className="font-mono text-[10px]">
              <span className="text-emerald-400">+{addTotal}</span>{' '}
              <span className="text-rose-400">-{delTotal}</span>
            </span>
          ) : null
        }
      >
        {diffSource === 'uncommitted' && !gitDiff?.is_git_repo ? (
          <p className="text-[11px] text-slate-500">Not a Git repository.</p>
        ) : displayedFiles.length === 0 ? (
          <p className="text-[11px] text-slate-500">
            {diffSource === 'uncommitted'
              ? 'Working tree clean.'
              : 'No files modified by the agent in this conversation yet.'}
          </p>
        ) : (
          <div className="space-y-0.5">
            {visibleFiles.map((file) => {
              const { name, dir } = splitPath(file.path);
              const tone = FILE_STATUS_COLOR[file.status] ?? 'text-slate-300';
              return (
                <button
                  key={file.path}
                  type="button"
                  onClick={() => openDiffFile(file.path, diffSource)}
                  title={file.path}
                  className="flex w-full items-center gap-2 rounded px-1.5 py-1 text-left transition hover:bg-[#161b22]"
                >
                  <span className={`w-3 shrink-0 font-mono text-[10px] font-semibold ${tone}`}>
                    {file.status}
                  </span>
                  <span className="shrink-0 text-[12px] text-slate-200">{name}</span>
                  {dir && <span className="min-w-0 truncate text-[11px] text-slate-500">{dir}</span>}
                </button>
              );
            })}
            {displayedFiles.length > 5 && (
              <button
                type="button"
                onClick={() => setShowAllFiles((v) => !v)}
                className="mt-1 px-1.5 text-[11px] text-slate-400 hover:text-slate-200"
              >
                {showAllFiles ? 'Show less' : `See all (${displayedFiles.length})`}
              </button>
            )}
          </div>
        )}
      </CollapsibleSection>

      {/* 5. Artifacts */}
      <CollapsibleSection
        title="Artifacts"
        count={artifacts.length}
        open={isOpen('artifacts', true)}
        onToggle={() => toggleSection('artifacts', true)}
      >
        {artifacts.length === 0 ? (
          <p className="text-[11px] text-slate-500">No artifacts in this session yet.</p>
        ) : (
          <div className="space-y-0.5">
            {artifacts.map((art) => (
              <button
                key={art.id}
                type="button"
                onClick={() => { void selectArtifact(activeConvId, art.id); setMode('artifact'); }}
                className="flex w-full items-center gap-2 rounded px-1.5 py-1 text-left text-[12px] text-slate-300 transition hover:bg-[#161b22] hover:text-slate-100"
              >
                <FileText className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                <span className="truncate">{art.title || art.filename}</span>
              </button>
            ))}
          </div>
        )}
      </CollapsibleSection>

      {/* 6. Session story.md */}
      <CollapsibleSection
        title="Session Story"
        open={isOpen('story', false)}
        onToggle={() => toggleSection('story', false)}
        headerExtra={
          <button
            type="button"
            onClick={() => setMode('brain')}
            className="text-[11px] text-sky-400 hover:text-sky-300"
          >
            Inspect Brain
          </button>
        }
      >
        {storyMd ? (
          <pre className="max-h-48 overflow-y-auto whitespace-pre-wrap rounded bg-[#0d1117] p-2.5 font-mono text-[11px] leading-relaxed text-slate-300">
            {storyMd}
          </pre>
        ) : (
          <p className="text-[11px] text-slate-500">No session story entries recorded yet.</p>
        )}
      </CollapsibleSection>

      {/* 7-8. Terminals & Skills Used */}
      <SessionTerminalsAndSkills
        workspaceId={activeWorkspaceId}
        toolRuns={detail?.tool_runs ?? []}
        liveTools={liveTools}
        messages={detail?.messages ?? []}
      />

      {/* 9. Loaded Hooks & Custom Hook Toggles */}
      <SessionHooksSection workspaceId={activeWorkspaceId} />
    </div>
  );
}
