import { useState } from 'react';
import {
  AlertTriangle,
  Check,
  ChevronDown,
  ChevronRight,
  Copy,
  Info,
  RotateCcw,
  Square,
} from 'lucide-react';

interface TurnStatusCardProps {
  status: string;
  messageId?: string;
  detail?: string | null;
  onRetry?: () => void;
}

interface StatusPresentation {
  label: string;
  summary: string;
  containerClass: string;
  iconClass: string;
  Icon: typeof Square;
}

function getStatusPresentation(status: string): StatusPresentation {
  switch (status) {
    case 'cancelled':
      return {
        label: 'Turn cancelled',
        summary: 'Stopped before completion. Partial output above is preserved.',
        containerClass: 'border-[#2d3440] bg-[#141922] text-slate-300',
        iconClass: 'text-slate-400',
        Icon: Square,
      };
    case 'interrupted':
      return {
        label: 'Turn interrupted',
        summary: 'This turn did not finish cleanly before the session ended.',
        containerClass: 'border-amber-500/30 bg-amber-500/8 text-amber-100',
        iconClass: 'text-amber-400',
        Icon: AlertTriangle,
      };
    default:
      return {
        label: `Turn ${status}`,
        summary: 'This turn ended in a non-complete state.',
        containerClass: 'border-sky-500/25 bg-sky-500/8 text-sky-100',
        iconClass: 'text-sky-400',
        Icon: Info,
      };
  }
}

export function TurnStatusCard({ status, messageId, detail, onRetry }: TurnStatusCardProps) {
  const [expanded, setExpanded] = useState(false);
  const [copied, setCopied] = useState(false);
  const { label, summary, containerClass, iconClass, Icon } = getStatusPresentation(status);

  const hasDetail = Boolean(detail?.trim() || messageId);
  const diagnosticText = [
    `Status: ${status}`,
    messageId ? `Message ID: ${messageId}` : null,
    detail?.trim() ? `Detail: ${detail.trim()}` : null,
  ]
    .filter(Boolean)
    .join('\n');

  const handleCopy = () => {
    void navigator.clipboard.writeText(diagnosticText).then(() => {
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    });
  };

  return (
    <div className={`rounded-2xl border px-3.5 py-2 text-xs ${containerClass}`}>
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2">
          <Icon className={`h-3.5 w-3.5 shrink-0 ${iconClass}`} />
          <span className="font-medium">{label}</span>
          <span className="truncate text-[11.5px] text-slate-400">{summary}</span>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          {hasDetail && (
            <button
              type="button"
              onClick={() => setExpanded((v) => !v)}
              aria-expanded={expanded}
              className="inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] text-slate-400 transition hover:bg-white/5 hover:text-slate-200"
            >
              {expanded ? (
                <ChevronDown className="h-3 w-3" />
              ) : (
                <ChevronRight className="h-3 w-3" />
              )}
              <span>Details</span>
            </button>
          )}
          <button
            type="button"
            onClick={handleCopy}
            title={copied ? 'Copied' : 'Copy status details'}
            aria-label={copied ? 'Copied' : 'Copy status details'}
            className="inline-flex items-center gap-1 rounded-full border border-white/10 px-2.5 py-0.5 text-[11px] text-slate-300 transition hover:bg-white/5 hover:text-white"
          >
            {copied ? (
              <Check className="h-3 w-3 text-emerald-400" />
            ) : (
              <Copy className="h-3 w-3" />
            )}
            <span>{copied ? 'Copied' : 'Copy'}</span>
          </button>
          {onRetry && (
            <button
              type="button"
              onClick={onRetry}
              className="inline-flex items-center gap-1 rounded-full bg-white/10 px-2.5 py-0.5 text-[11px] font-medium text-slate-100 transition hover:bg-white/15"
            >
              <RotateCcw className="h-3 w-3" />
              <span>Retry</span>
            </button>
          )}
        </div>
      </div>

      {expanded && hasDetail && (
        <pre className="mt-2 overflow-x-auto rounded-xl border border-white/8 bg-[#0d1117]/80 px-3 py-2 font-mono text-[11px] leading-relaxed text-slate-400 whitespace-pre-wrap break-all">
          {diagnosticText}
        </pre>
      )}
    </div>
  );
}
