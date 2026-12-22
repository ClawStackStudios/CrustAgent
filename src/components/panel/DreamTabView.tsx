import { useEffect, useState } from 'react';
import { Check, Moon, Play, Settings, X } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { DreamProposal, DreamReport } from '../../lib/types';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import { useChatStreamStore } from '../../state/useChatStreamStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { StepChecklistCard } from '../chat/StepChecklistCard';
import { StatusPill } from '../shared/StatusPill';

function describeProposal(p: DreamProposal): { badge: string; title: string; detail: string } {
  switch (p.kind) {
    case 'promote_habit':
      return { badge: 'Promote', title: p.summary, detail: `${p.workspace_name} (${p.evidence_count}x) — ${p.content}` };
    case 'merge_or_update_story':
      return { badge: 'Merge', title: p.new_summary, detail: `${p.reason} — ${p.new_content}` };
    case 'forget_stale':
      return { badge: 'Forget', title: `Remove ${p.entry_id} (${p.tier})`, detail: p.reason };
    case 'suggest_whitelist_rule':
      return { badge: 'Whitelist', title: p.description, detail: `${p.tool_matcher} [${p.condition_kind}]: ${p.pattern}` };
  }
}

export function DreamTabView() {
  const activeWsId = useWorkbenchStore((s) => s.activeWorkspaceId);
  const loadBrain = useBrainPanelStore((s) => s.loadBrain);
  const openSettings = useSettingsStore((s) => s.openModal);
  const dreamProgress = useChatStreamStore((s) => s.dreamProgress);
  const [report, setReport] = useState<DreamReport | null>(null);
  const [running, setRunning] = useState(false);
  const [busyId, setBusyId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    void ipc.getLatestDreamReport().then(setReport).catch(() => {});
  }, []);

  const handleRunDream = async () => {
    setRunning(true);
    setError(null);
    try {
      const rep = await ipc.runCorpusDream(activeWsId);
      setReport(rep);
    } catch (e) {
      setError(formatIpcError(e));
    } finally {
      setRunning(false);
    }
  };

  const handleAction = async (id: string, approve: boolean) => {
    setBusyId(id);
    setError(null);
    try {
      const next = approve ? await ipc.applyDreamProposal(id) : await ipc.dismissDreamProposal(id);
      setReport(next);
      if (approve && activeWsId) {
        void loadBrain(activeWsId);
      }
    } catch (e) {
      setError(formatIpcError(e));
    } finally {
      setBusyId(null);
    }
  };

  return (
    <div className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <button
          type="button"
          disabled={running}
          onClick={() => void handleRunDream()}
          className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-lg bg-violet-500/20 px-3 py-1.5 text-xs font-medium text-violet-200 ring-1 ring-violet-400/40 transition hover:bg-violet-500/30 disabled:opacity-50"
        >
          <Play className="h-3.5 w-3.5" />
          <span>{running ? 'Dreaming Across Corpus...' : 'Dream Across Corpus'}</span>
        </button>
        <button
          type="button"
          onClick={() => openSettings('background')}
          title="Background Agent Settings"
          aria-label="Background Agent Settings"
          className="rounded-lg border border-[#262c36] bg-[#161b22] p-1.5 text-slate-400 transition hover:text-slate-100"
        >
          <Settings className="h-3.5 w-3.5" />
        </button>
      </div>

      {error && (
        <div className="rounded-lg border border-rose-500/30 bg-rose-500/10 px-3 py-2 text-[11px] text-rose-300">
          {error}
        </div>
      )}

      {dreamProgress && dreamProgress.steps.length > 0 && (running || dreamProgress.running || error) && (
        <div className="space-y-1">
          <div className="flex items-center justify-between px-1 text-[10px] text-slate-500">
            <span className="truncate font-mono">{dreamProgress.model_id}</span>
            <span>{dreamProgress.chars_received} chars</span>
          </div>
          <StepChecklistCard
            steps={dreamProgress.steps}
            isStreaming={running || dreamProgress.running}
          />
        </div>
      )}

      {!report ? (
        <div className="rounded-lg border border-dashed border-[#262c36] p-5 text-center text-xs text-slate-500">
          <Moon className="mx-auto mb-2 h-5 w-5 text-slate-600" />
          No dream report yet. Run a pass to mine patterns, friction, and cleanup proposals across sessions.
        </div>
      ) : (
        <>
          <div className="rounded-lg border border-[#262c36] bg-[#0d1117] p-3">
            <div className="mb-1 flex items-center justify-between text-[10px] text-slate-500">
              <span>
                {report.workspaces_scanned} ws · {report.sessions_scanned} sessions
              </span>
              <span className="truncate max-w-[140px]">{report.model_id}</span>
            </div>
            <p className="whitespace-pre-wrap text-xs leading-relaxed text-slate-300">
              {report.dream_log}
            </p>
          </div>

          <div className="space-y-2">
            {report.proposals.map((p) => {
              const info = describeProposal(p);
              const isPending = p.status === 'pending';
              return (
                <div key={p.id} className="rounded-lg border border-[#262c36] bg-[#0d1117] p-3">
                  <div className="flex items-center justify-between gap-2">
                    <div className="flex items-center gap-1.5">
                      <StatusPill tone="violet">{info.badge}</StatusPill>
                      <StatusPill tone={p.status === 'applied' ? 'emerald' : 'slate'}>
                        {p.status}
                      </StatusPill>
                    </div>
                    {isPending && (
                      <div className="flex items-center gap-1">
                        <button
                          type="button"
                          disabled={busyId === p.id}
                          onClick={() => void handleAction(p.id, true)}
                          className="inline-flex items-center gap-1 rounded bg-emerald-500/20 px-2 py-0.5 text-[11px] text-emerald-200 hover:bg-emerald-500/30 disabled:opacity-50"
                        >
                          <Check className="h-3 w-3" />
                          Approve
                        </button>
                        <button
                          type="button"
                          disabled={busyId === p.id}
                          onClick={() => void handleAction(p.id, false)}
                          className="inline-flex items-center gap-1 rounded bg-[#1a202b] px-2 py-0.5 text-[11px] text-slate-400 hover:text-slate-200 disabled:opacity-50"
                        >
                          <X className="h-3 w-3" />
                          Dismiss
                        </button>
                      </div>
                    )}
                  </div>
                  <p className="mt-1.5 text-xs font-medium text-slate-200">{info.title}</p>
                  <p className="mt-0.5 text-[11px] text-slate-400">{info.detail}</p>
                </div>
              );
            })}
          </div>
        </>
      )}
    </div>
  );
}
