import { useEffect, useState } from 'react';
import { CheckCircle2, Loader2, Play, Settings2, Sparkles, XCircle } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import { useSettingsStore } from '../../state/useSettingsStore';

interface FirstRunCardProps {
  workspaceName: string;
  selectedModelId: string;
  onStartInterview: () => void;
}

type TestState =
  | { status: 'idle' }
  | { status: 'running' }
  | { status: 'ok'; detail: string }
  | { status: 'err'; detail: string };

const DISMISS_KEY = 'crustagent.interview_invite_dismissed';

export function FirstRunCard({
  workspaceName,
  selectedModelId,
  onStartInterview,
}: FirstRunCardProps) {
  const openModal = useSettingsStore((s) => s.openModal);
  const [hasCoreFiles, setHasCoreFiles] = useState<boolean | null>(null);
  const [dismissed, setDismissed] = useState<boolean>(() => {
    try {
      return window.localStorage.getItem(DISMISS_KEY) === '1';
    } catch {
      return false;
    }
  });
  const [testState, setTestState] = useState<TestState>({ status: 'idle' });

  useEffect(() => {
    void ipc
      .readGlobalCoreFiles()
      .then((list) => setHasCoreFiles(list.some((f) => f.exists)))
      .catch(() => setHasCoreFiles(true));
  }, []);

  const handleDismiss = () => {
    setDismissed(true);
    try {
      window.localStorage.setItem(DISMISS_KEY, '1');
    } catch {
      // ignore storage unavailability
    }
  };

  const handleTestModel = async () => {
    if (!selectedModelId) return;
    setTestState({ status: 'running' });
    try {
      const res = await ipc.testChatModel(selectedModelId);
      setTestState(
        res.ok
          ? { status: 'ok', detail: `${res.latency_ms}ms · ${res.detail}` }
          : { status: 'err', detail: res.detail },
      );
    } catch (e) {
      setTestState({ status: 'err', detail: formatIpcError(e) });
    }
  };

  if (dismissed || hasCoreFiles !== false) {
    return (
      <div className="rounded-2xl border border-dashed border-[#262c36] bg-[#131820]/60 p-8 text-center">
        <p className="text-sm font-medium text-slate-200">
          Ready to pair program in <span className="font-mono text-sky-300">{workspaceName}</span>
        </p>
        <p className="mt-1.5 text-xs text-slate-400">
          Ask CrustAgent to explore files, make targeted edits, run gated terminal checks, or render
          a Markdown &amp; Mermaid artifact.
        </p>
      </div>
    );
  }

  return (
    <div className="mx-auto max-w-xl space-y-4 rounded-[28px] border border-sky-500/25 bg-[#131820]/90 p-6 shadow-xl">
      <div className="flex items-start justify-between gap-3">
        <div>
          <span className="inline-flex items-center gap-1.5 rounded-full border border-sky-500/30 bg-sky-500/10 px-2.5 py-0.5 text-[10px] font-medium text-sky-300">
            <Sparkles className="h-3 w-3" />
            Optional First Meeting
          </span>
          <h3 className="mt-2 text-base font-semibold text-slate-100">
            Welcome to CrustAgent
          </h3>
          <p className="mt-1 text-xs leading-relaxed text-slate-400">
            No global identity files exist in <code className="font-mono text-slate-300">~/.crustagent/</code> yet.
            Take 2 minutes for a natural <code className="font-mono text-sky-300">/interview</code> so I learn how you like to work—or skip it and jump straight in.
          </p>
        </div>
      </div>

      <div className="flex flex-wrap items-center gap-2 rounded-2xl border border-[#262c36] bg-[#0d1117] px-3.5 py-2.5 text-[11px]">
        <span className="inline-flex items-center gap-1 text-emerald-300">
          <CheckCircle2 className="h-3.5 w-3.5" />
          API key ready
        </span>
        <span className="text-slate-600">·</span>
        <span className="truncate font-mono text-slate-300" title={selectedModelId}>
          {selectedModelId || 'No model selected'}
        </span>
        {selectedModelId && (
          <button
            type="button"
            disabled={testState.status === 'running'}
            onClick={() => void handleTestModel()}
            className="ml-auto inline-flex items-center gap-1 rounded-full border border-[#262c36] bg-[#131820] px-2.5 py-1 text-[10px] font-medium text-slate-200 transition hover:border-sky-400/50 disabled:opacity-40"
          >
            {testState.status === 'running' ? (
              <Loader2 className="h-3 w-3 animate-spin" />
            ) : (
              <Play className="h-3 w-3" />
            )}
            Test Model
          </button>
        )}
      </div>

      {testState.status === 'ok' && (
        <div className="flex items-center gap-1.5 rounded-xl bg-emerald-500/10 px-3 py-1.5 text-[11px] text-emerald-300">
          <CheckCircle2 className="h-3.5 w-3.5 shrink-0" />
          <span>Model live check passed ({testState.detail})</span>
        </div>
      )}
      {testState.status === 'err' && (
        <div className="flex items-center gap-1.5 rounded-xl bg-rose-500/10 px-3 py-1.5 text-[11px] text-rose-300">
          <XCircle className="h-3.5 w-3.5 shrink-0" />
          <span className="truncate">{testState.detail}</span>
        </div>
      )}

      <div className="flex flex-wrap items-center justify-between gap-2 pt-1">
        <button
          type="button"
          onClick={() => openModal('identity')}
          className="inline-flex items-center gap-1.5 rounded-full px-3 py-1.5 text-[11px] font-medium text-slate-400 transition hover:bg-[#1a202b] hover:text-slate-200"
        >
          <Settings2 className="h-3.5 w-3.5" />
          Manual Setup
        </button>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={handleDismiss}
            className="rounded-full border border-[#262c36] bg-[#0d1117] px-3.5 py-1.5 text-[11px] font-medium text-slate-300 transition hover:border-slate-500 hover:text-white"
          >
            Start coding now
          </button>
          <button
            type="button"
            onClick={onStartInterview}
            className="inline-flex items-center gap-1.5 rounded-full bg-sky-500 px-4 py-1.5 text-[11px] font-semibold text-slate-950 transition hover:bg-sky-400"
          >
            <Sparkles className="h-3.5 w-3.5" />
            Run /interview
          </button>
        </div>
      </div>
    </div>
  );
}
