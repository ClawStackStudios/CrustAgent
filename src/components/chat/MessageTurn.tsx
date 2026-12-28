import { memo, useMemo, useState } from 'react';
import { Check, Copy, GitFork, Loader2 } from 'lucide-react';
import type { MessageRecord, ToolRunRecord } from '../../lib/types';
import type { StepItem } from '../../state/useStepsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { MarkdownView } from '../shared/MarkdownView';
import { FilesChangedPill } from './FilesChangedPill';
import { StepChecklistCard } from './StepChecklistCard';
import { ThinkingAccordion } from './ThinkingAccordion';
import { type ActivityToolItem, TurnActivityAccordion } from './TurnActivityAccordion';
import { TurnStatusCard } from './TurnStatusCard';

interface MessageTurnProps {
  message: MessageRecord;
  toolRuns: ToolRunRecord[];
  isCompactionBoundary?: boolean;
  onReview?: () => void;
}

function extractTurnSteps(toolRuns: ToolRunRecord[]): StepItem[] {
  for (let i = toolRuns.length - 1; i >= 0; i--) {
    const tr = toolRuns[i];
    if (tr.tool_name !== 'update_steps') continue;
    for (const raw of [tr.result_json, tr.args_json]) {
      if (!raw) continue;
      try {
        const parsed = JSON.parse(raw) as { steps?: StepItem[] };
        if (Array.isArray(parsed.steps) && parsed.steps.length > 0) {
          return parsed.steps;
        }
      } catch {
        // ignore malformed json
      }
    }
  }
  return [];
}

function formatRelativeTime(iso: string): string {
  const ts = Date.parse(iso);
  if (Number.isNaN(ts)) return '';
  const diffSecs = Math.max(0, Math.floor((Date.now() - ts) / 1000));
  if (diffSecs < 60) return 'just now';
  const mins = Math.floor(diffSecs / 60);
  if (mins < 60) return `${mins}m ago`;
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return `${hrs}h ago`;
  const days = Math.floor(hrs / 24);
  return `${days}d ago`;
}

export const MessageTurn = memo(function MessageTurn({
  message,
  toolRuns,
  isCompactionBoundary = false,
  onReview,
}: MessageTurnProps) {
  const [copied, setCopied] = useState(false);
  const [forking, setForking] = useState(false);
  const forkConversation = useWorkbenchStore((s) => s.forkConversation);

  const activityTools = useMemo<ActivityToolItem[]>(
    () =>
      toolRuns.map((tr) => ({
        id: tr.id,
        toolName: tr.tool_name,
        toolSummary: tr.tool_summary,
        status: tr.status,
        argsJson: tr.args_json,
        resultJson: tr.result_json,
        durationMs: tr.duration_ms,
      })),
    [toolRuns],
  );
  const turnSteps = useMemo(() => extractTurnSteps(toolRuns), [toolRuns]);

  if (message.role === 'tool') return null;

  const handleCopy = () => {
    void navigator.clipboard.writeText(message.content).then(() => {
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    });
  };

  const handleFork = () => {
    if (forking) return;
    setForking(true);
    void forkConversation(message.conversation_id, message.id).finally(() => setForking(false));
  };

  const relTime = formatRelativeTime(message.created_at);

  if (message.role === 'user') {
    return (
      <div className="group space-y-1">
        <div className="ml-auto max-w-[85%] rounded-2xl border border-[#262c36] bg-[#161b22] px-4 py-2.5 text-[13.5px] leading-relaxed text-slate-100 whitespace-pre-wrap break-words">
          {message.content}
        </div>
        <div className="flex items-center justify-end gap-2 pr-1 text-slate-500 opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100">
          {relTime && <span className="text-[11px]">{relTime}</span>}
          <button
            type="button"
            onClick={handleCopy}
            title={copied ? 'Copied' : 'Copy message'}
            aria-label={copied ? 'Copied' : 'Copy message'}
            className="rounded-full p-1.5 transition hover:bg-[#161b22] hover:text-slate-200"
          >
            {copied ? (
              <Check className="h-3.5 w-3.5 text-emerald-400" />
            ) : (
              <Copy className="h-3.5 w-3.5" />
            )}
          </button>
          <button
            type="button"
            onClick={handleFork}
            disabled={forking}
            title="Fork conversation from here"
            aria-label="Fork conversation from here"
            className="rounded-full p-1.5 transition hover:bg-[#161b22] hover:text-slate-200 disabled:opacity-50"
          >
            {forking ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin text-sky-400" />
            ) : (
              <GitFork className="h-3.5 w-3.5" />
            )}
          </button>
        </div>
        {isCompactionBoundary && <CompactionDivider />}
      </div>
    );
  }

  return (
    <div className="group space-y-1.5">
      {message.reasoning && <ThinkingAccordion reasoning={message.reasoning} />}

      {activityTools.length > 0 && <TurnActivityAccordion tools={activityTools} />}

      {turnSteps.length > 0 && <StepChecklistCard steps={turnSteps} isStreaming={false} />}

      {message.content.trim().length > 0 && <MarkdownView content={message.content} />}

      {toolRuns.length > 0 && onReview && (
        <FilesChangedPill toolRuns={toolRuns} onReview={onReview} />
      )}

      {message.status !== 'complete' && (
        <TurnStatusCard status={message.status} messageId={message.id} />
      )}

      {message.content.trim().length > 0 && (
        <div className="flex items-center gap-2 pt-0.5 text-slate-500 opacity-0 transition-opacity group-hover:opacity-100 focus-within:opacity-100">
          <button
            type="button"
            onClick={handleCopy}
            title={copied ? 'Copied' : 'Copy response'}
            aria-label={copied ? 'Copied' : 'Copy response'}
            className="rounded-full p-1.5 transition hover:bg-[#161b22] hover:text-slate-200"
          >
            {copied ? (
              <Check className="h-3.5 w-3.5 text-emerald-400" />
            ) : (
              <Copy className="h-3.5 w-3.5" />
            )}
          </button>
          <button
            type="button"
            onClick={handleFork}
            disabled={forking}
            title="Fork conversation from here"
            aria-label="Fork conversation from here"
            className="rounded-full p-1.5 transition hover:bg-[#161b22] hover:text-slate-200 disabled:opacity-50"
          >
            {forking ? (
              <Loader2 className="h-3.5 w-3.5 animate-spin text-sky-400" />
            ) : (
              <GitFork className="h-3.5 w-3.5" />
            )}
          </button>
          {relTime && <span className="text-[11px]">{relTime}</span>}
        </div>
      )}

      {isCompactionBoundary && <CompactionDivider />}
    </div>
  );
});

function CompactionDivider() {
  return (
    <div className="flex items-center gap-2 py-1 text-[11px] text-violet-300/80">
      <div className="h-px flex-1 bg-violet-500/30" />
      <span>Compacted checkpoint saved above</span>
      <div className="h-px flex-1 bg-violet-500/30" />
    </div>
  );
}
