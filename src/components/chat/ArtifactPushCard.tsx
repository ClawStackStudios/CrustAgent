import { CheckCircle2, Compass, FileText, ListChecks, PanelRightOpen, Play } from 'lucide-react';
import type { ToolRunRecord } from '../../lib/types';

export type PushArtifactKind = 'general' | 'task_list' | 'walkthrough' | 'plan';

export interface PushArtifactEntry {
  key: string;
  messageId: string | 'live';
  artifactId?: string;
  filename: string;
  title: string;
  summary: string;
  artifactKind: PushArtifactKind;
  requestFeedback?: boolean;
  progress: { done: number; total: number } | null;
}

function safeJson(raw: string | null | undefined): Record<string, unknown> | null {
  if (!raw) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    return parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null;
  } catch {
    return null;
  }
}

function countChecklist(md: unknown): { done: number; total: number } | null {
  if (typeof md !== 'string') return null;
  const matches = md.match(/^\s*[-*]\s+\[([ xX/])\]/gm);
  if (!matches || matches.length === 0) return null;
  const done = matches.filter((m) => /\[[xX]\]/.test(m)).length;
  return { done, total: matches.length };
}

function inferKind(raw: unknown, filename: string): PushArtifactKind {
  if (raw === 'task_list' || raw === 'walkthrough' || raw === 'plan' || raw === 'general') return raw;
  const lower = filename.toLowerCase();
  if (lower === 'task_list.md') return 'task_list';
  if (lower === 'walkthrough.md') return 'walkthrough';
  return 'general';
}

export function extractPushArtifacts(
  toolRuns: ToolRunRecord[],
  liveTools?: Array<{ toolRunId: string; toolName: string; argsPreview: string; resultJson: string | null; status: string }>,
): PushArtifactEntry[] {
  const entries: PushArtifactEntry[] = [];
  let firstTaskListIdx: number | null = null;

  const pushFrom = (id: string, messageId: string | 'live', name: string, status: string, argsRaw: string, resRaw: string | null) => {
    if (name !== 'write_artifact' || status !== 'succeeded') return;
    const res = safeJson(resRaw);
    const args = safeJson(argsRaw);
    const pushed = res?.push_to_user === true || args?.push_to_user === true;
    if (!pushed) return;

    const filename = String(res?.filename ?? args?.filename ?? 'artifact.md');
    const artifactKind = inferKind(res?.artifact_kind ?? args?.artifact_kind, filename);
    const requestFeedback = res?.request_feedback === true || args?.request_feedback === true;
    const title = String(res?.title ?? args?.title ?? filename);
    const summary = String(res?.summary ?? args?.summary ?? '');
    const artifactId = typeof res?.artifact_id === 'string' ? res.artifact_id : undefined;
    const progress = artifactKind === 'task_list' ? countChecklist(args?.content) : null;

    if (artifactKind === 'task_list' && firstTaskListIdx !== null) {
      const existing = entries[firstTaskListIdx];
      entries[firstTaskListIdx] = { ...existing, artifactId: artifactId ?? existing.artifactId, title, summary, requestFeedback, progress: progress ?? existing.progress };
      return;
    }
    if (artifactKind === 'task_list') firstTaskListIdx = entries.length;
    entries.push({ key: id, messageId, artifactId, filename, title, summary, artifactKind, requestFeedback, progress });
  };

  for (const tr of toolRuns) pushFrom(tr.id, tr.message_id, tr.tool_name, tr.status, tr.args_json, tr.result_json);
  for (const lt of liveTools ?? []) pushFrom(lt.toolRunId, 'live', lt.toolName, lt.status, lt.argsPreview, lt.resultJson);
  return entries;
}

const KIND_META: Record<PushArtifactKind, { label: string; accent: string; Icon: typeof FileText }> = {
  task_list: { label: 'Task List', accent: 'border-emerald-500/35 bg-emerald-500/5 text-emerald-300', Icon: ListChecks },
  walkthrough: { label: 'Walkthrough', accent: 'border-indigo-500/35 bg-indigo-500/5 text-indigo-300', Icon: Compass },
  plan: { label: 'Plan', accent: 'border-amber-500/35 bg-amber-500/5 text-amber-300', Icon: FileText },
  general: { label: 'Artifact', accent: 'border-sky-500/35 bg-sky-500/5 text-sky-300', Icon: FileText },
};

export function ArtifactPushCard({
  entry,
  isPlanAwaitingProceed = false,
  onOpenInPanel,
  onProceed,
}: {
  entry: PushArtifactEntry;
  isPlanAwaitingProceed?: boolean;
  onOpenInPanel: (entry: PushArtifactEntry) => void;
  onProceed?: () => void;
}) {
  const { label, accent, Icon } = KIND_META[entry.artifactKind];
  return (
    <div className={`flex items-center justify-between gap-3 rounded-xl border px-3.5 py-2.5 ${accent}`}>
      <div className="flex min-w-0 items-start gap-2.5">
        <Icon className="mt-0.5 h-4 w-4 shrink-0" />
        <div className="min-w-0">
          <div className="flex flex-wrap items-center gap-2">
            <span className="text-[11px] font-semibold uppercase tracking-wide">{label}</span>
            <code className="truncate font-mono text-xs text-slate-200">{entry.filename}</code>
            {entry.requestFeedback && (
              <span className="rounded-full bg-amber-500/15 px-2 py-0.5 text-[10px] font-medium text-amber-200">
                Needs review
              </span>
            )}
            {entry.progress && (
              <span className="inline-flex items-center gap-1 rounded-full bg-emerald-500/15 px-2 py-0.5 text-[11px] font-medium text-emerald-200">
                <CheckCircle2 className="h-3 w-3" />
                {entry.progress.done}/{entry.progress.total}
              </span>
            )}
          </div>
          <p className="truncate text-xs font-medium text-slate-100">{entry.title}</p>
          {entry.summary && <p className="line-clamp-1 text-[11px] text-slate-400">{entry.summary}</p>}
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-1.5">
        {((entry.artifactKind === 'plan' && isPlanAwaitingProceed) || entry.requestFeedback) && onProceed && (
          <button
            type="button"
            onClick={onProceed}
            className="inline-flex items-center gap-1 rounded-md bg-amber-400 px-2.5 py-1 text-xs font-semibold text-slate-950 transition hover:bg-amber-300"
          >
            <Play className="h-3 w-3" />
            Proceed
          </button>
        )}
        <button
          type="button"
          onClick={() => onOpenInPanel(entry)}
          className="inline-flex items-center gap-1 rounded-md border border-[#262c36] bg-[#131820] px-2.5 py-1 text-xs font-medium text-slate-200 transition hover:border-slate-500 hover:bg-[#161b22]"
        >
          <PanelRightOpen className="h-3.5 w-3.5" />
          Open in Panel
        </button>
      </div>
    </div>
  );
}
