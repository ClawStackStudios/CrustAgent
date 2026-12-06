import { memo } from 'react';
import { User } from 'lucide-react';
import type { MessageRecord, ToolRunRecord } from '../../lib/types';
import { MarkdownView } from '../shared/MarkdownView';
import { ThinkingAccordion } from './ThinkingAccordion';
import { ToolRunPill } from './ToolRunPill';

interface MessageTurnProps {
  message: MessageRecord;
  toolRuns: ToolRunRecord[];
  isCompactionBoundary?: boolean;
}

export const MessageTurn = memo(function MessageTurn({
  message,
  toolRuns,
  isCompactionBoundary = false,
}: MessageTurnProps) {
  if (message.role === 'tool') return null;

  if (message.role === 'user') {
    return (
      <div className="space-y-3">
        <div className="flex items-start gap-3 rounded-xl border border-[#262c36] bg-[#131820] px-4 py-3">
          <div className="mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-slate-700/60 text-slate-300">
            <User className="h-3.5 w-3.5" />
          </div>
          <div className="min-w-0 flex-1 whitespace-pre-wrap break-words text-[13.5px] leading-relaxed text-slate-100">
            {message.content}
          </div>
        </div>
        {isCompactionBoundary && <CompactionDivider />}
      </div>
    );
  }

  return (
    <div className="space-y-3">
      {message.reasoning && <ThinkingAccordion reasoning={message.reasoning} />}

      {toolRuns.length > 0 && (
        <div className="flex flex-wrap gap-1.5">
          {toolRuns.map((tr) => (
            <ToolRunPill
              key={tr.id}
              toolName={tr.tool_name}
              toolSummary={tr.tool_summary}
              status={tr.status}
              argsJson={tr.args_json}
              resultJson={tr.result_json}
              durationMs={tr.duration_ms}
            />
          ))}
        </div>
      )}

      {message.content.trim().length > 0 && <MarkdownView content={message.content} />}

      {message.status !== 'complete' && (
        <div className="text-[11px] italic text-slate-500">Turn {message.status}</div>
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
