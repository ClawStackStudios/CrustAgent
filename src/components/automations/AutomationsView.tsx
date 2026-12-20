import { useEffect, useState } from 'react';
import {
  ChevronDown,
  ChevronRight,
  Clock,
  Play,
  Plus,
  Sparkles,
  Trash2,
} from 'lucide-react';
import {
  EMPTY_RUNS,
  useAutomationsStore,
  type AutomationRecord,
} from '../../state/useAutomationsStore';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { AutomationForm } from './AutomationForm';

function formatWhen(raw: string | null): string {
  if (!raw) return '—';
  const d = new Date(raw);
  return Number.isNaN(d.getTime()) ? raw : d.toLocaleString();
}

function AutomationCard({
  auto,
  wsName,
}: {
  auto: AutomationRecord;
  wsName: string;
}) {
  const { toggleAutomation, deleteAutomation, runNow, loadRuns } = useAutomationsStore();
  const runs = useAutomationsStore((s) => s.runsByAutoId[auto.id]) ?? EMPTY_RUNS;
  const [expanded, setExpanded] = useState(false);
  const [running, setRunning] = useState(false);

  const toggleExpand = () => {
    const next = !expanded;
    setExpanded(next);
    if (next) void loadRuns(auto.id);
  };

  return (
    <div className="rounded-xl border border-[#262c36] bg-[#131820] p-4">
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0 flex-1">
          <div className="flex flex-wrap items-center gap-2">
            <h3 className="truncate text-sm font-semibold text-slate-100">{auto.name}</h3>
            <span className="rounded bg-[#1e2633] px-1.5 py-0.5 text-[10px] text-slate-300">
              {wsName}
            </span>
            <span className="rounded bg-sky-500/10 px-1.5 py-0.5 font-mono text-[10px] text-sky-300">
              {auto.cadence === 'custom'
                ? auto.cron_expr
                : `${auto.cadence}${auto.cadence === 'hourly' ? '' : ` @ ${auto.time_hhmm}`}`}
            </span>
          </div>
          <p className="mt-1 line-clamp-2 text-xs text-slate-400">{auto.prompt}</p>
          <div className="mt-2 flex flex-wrap gap-3 font-mono text-[10px] text-slate-500">
            <span>Next: {formatWhen(auto.next_run_at)}</span>
            <span>Last: {formatWhen(auto.last_run_at)}</span>
            <span>Mode: {auto.conversation_mode === 'same' ? 'same chat' : 'new chat'}</span>
          </div>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            disabled={running}
            onClick={() => {
              setRunning(true);
              void runNow(auto.id).finally(() => setRunning(false));
            }}
            title="Run now"
            className="rounded-md border border-[#262c36] bg-[#0d1117] p-1.5 text-emerald-300 transition hover:bg-[#1e2633] disabled:opacity-50"
          >
            <Play className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => void toggleAutomation(auto.id, !auto.enabled)}
            className={`rounded-md border px-2 py-1 text-[10px] font-semibold transition ${
              auto.enabled
                ? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300'
                : 'border-[#262c36] bg-[#0d1117] text-slate-500'
            }`}
          >
            {auto.enabled ? 'Armed' : 'Paused'}
          </button>
          <button
            type="button"
            onClick={() => void deleteAutomation(auto.id)}
            title="Delete automation"
            className="rounded-md border border-[#262c36] bg-[#0d1117] p-1.5 text-slate-500 transition hover:border-red-500/40 hover:text-red-300"
          >
            <Trash2 className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <button
        type="button"
        onClick={toggleExpand}
        className="mt-3 flex items-center gap-1 text-[11px] text-slate-400 hover:text-slate-200"
      >
        {expanded ? <ChevronDown className="h-3.5 w-3.5" /> : <ChevronRight className="h-3.5 w-3.5" />}
        <span>Run History</span>
      </button>

      {expanded && (
        <div className="mt-2 space-y-1 border-t border-[#262c36] pt-2">
          {runs.length === 0 ? (
            <p className="text-[11px] text-slate-600">No runs yet.</p>
          ) : (
            runs.map((r) => (
              <div
                key={r.id}
                className="flex items-center justify-between gap-2 font-mono text-[10px] text-slate-400"
              >
                <span className="truncate">{formatWhen(r.started_at)}</span>
                <span className="truncate text-slate-500">{r.summary ?? ''}</span>
                <span
                  className={
                    r.status === 'succeeded'
                      ? 'text-emerald-300'
                      : r.status === 'skipped'
                        ? 'text-amber-300'
                        : 'text-red-300'
                  }
                >
                  {r.status}
                </span>
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}

export function AutomationsView() {
  const { workspaces, activeWorkspaceId, createNewChat } = useWorkbenchStore();
  const { models, settings } = useSettingsStore();
  const { automations, loadAutomations, createAutomation, setViewOpen } = useAutomationsStore();
  const [creating, setCreating] = useState(false);

  useEffect(() => {
    void loadAutomations(null);
  }, [loadAutomations]);

  const handleSetUpInChat = async () => {
    setViewOpen(false);
    await createNewChat(settings.default_model_id);
  };

  if (creating) {
    return (
      <div className="h-full overflow-y-auto bg-[#0d1117]">
        <AutomationForm
          workspaces={workspaces}
          defaultWorkspaceId={activeWorkspaceId}
          models={models}
          defaultModelId={settings.default_model_id}
          onCancel={() => setCreating(false)}
          onCreate={async (input) => {
            await createAutomation(input);
            setCreating(false);
          }}
        />
      </div>
    );
  }

  return (
    <div className="flex h-full flex-col overflow-y-auto bg-[#0d1117] p-6">
      <div className="mx-auto w-full max-w-3xl space-y-5">
        <div className="flex items-center justify-between gap-3">
          <h1 className="text-lg font-semibold text-slate-100">Automations</h1>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={() => void handleSetUpInChat()}
              className="inline-flex items-center gap-1.5 rounded-lg border border-[#262c36] bg-[#161b22] px-3 py-1.5 text-xs font-medium text-slate-200 transition hover:bg-[#212835]"
            >
              <Sparkles className="h-3.5 w-3.5 text-sky-400" />
              Create with Prompt
            </button>
            <button
              type="button"
              onClick={() => setCreating(true)}
              className="inline-flex items-center gap-1.5 rounded-lg bg-[#1f2633] px-3 py-1.5 text-xs font-medium text-slate-100 ring-1 ring-[#303846] transition hover:bg-[#283142]"
            >
              <Plus className="h-3.5 w-3.5" />
              New
            </button>
          </div>
        </div>

        <div className="flex items-center justify-between gap-4 rounded-xl border border-sky-500/30 bg-sky-500/5 p-4">
          <div className="flex items-start gap-3">
            <Sparkles className="mt-0.5 h-4 w-4 shrink-0 text-sky-400" />
            <div>
              <p className="text-xs font-semibold text-slate-100">
                Set up or change an automation in chat
              </p>
              <p className="mt-0.5 text-[11px] text-slate-400">
                Describe what should run and when — the agent can ask follow-up questions and configure the schedule for you.
              </p>
            </div>
          </div>
          <button
            type="button"
            onClick={() => void handleSetUpInChat()}
            className="shrink-0 rounded-lg bg-sky-500 px-3 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-sky-400"
          >
            Set up in chat
          </button>
        </div>

        {automations.length === 0 ? (
          <div className="flex flex-col items-start justify-center rounded-xl border border-dashed border-[#262c36] p-8 text-left">
            <Clock className="mb-2 h-5 w-5 text-slate-600" />
            <p className="text-sm font-medium text-slate-200">No automations yet</p>
            <p className="mt-1 text-xs text-slate-500">
              Run a prompt on a schedule, like a morning summary of yesterday&apos;s changes. Runs show up here.
            </p>
          </div>
        ) : (
          <div className="space-y-3">
            {automations.map((auto) => (
              <AutomationCard
                key={auto.id}
                auto={auto}
                wsName={workspaces.find((w) => w.id === auto.workspace_id)?.name ?? 'Workspace'}
              />
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
