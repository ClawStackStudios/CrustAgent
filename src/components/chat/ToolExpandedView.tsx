import { useState } from 'react';
import { Check, Copy } from 'lucide-react';
import type { ActivityToolItem } from './TurnActivityAccordion';

function safeJson(raw: string | null | undefined): Record<string, unknown> | null {
  if (!raw) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    return parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null;
  } catch {
    return null;
  }
}

export function extractExitCode(resultJson: string | null): number | null {
  const parsed = safeJson(resultJson);
  if (!parsed) return null;
  const raw = parsed.exit_code ?? parsed.exitCode;
  return typeof raw === 'number' && Number.isFinite(raw) ? raw : null;
}

export function ToolOutcomeChip({
  status,
  exitCode,
}: {
  status: string;
  exitCode?: number | null;
}) {
  if (status === 'failed') {
    return (
      <span className="shrink-0 rounded-full border border-red-500/35 bg-red-500/12 px-2 py-0.5 text-[10px] font-medium text-red-300">
        failed
      </span>
    );
  }
  if (status === 'denied') {
    return (
      <span className="shrink-0 rounded-full border border-amber-500/35 bg-amber-500/12 px-2 py-0.5 text-[10px] font-medium text-amber-300">
        denied
      </span>
    );
  }
  if (status === 'cancelled') {
    return (
      <span className="shrink-0 rounded-full border border-[#30363d] bg-[#161b22] px-2 py-0.5 text-[10px] font-medium text-slate-400">
        cancelled
      </span>
    );
  }
  if (typeof exitCode === 'number') {
    const ok = exitCode === 0;
    return (
      <span
        className={`shrink-0 rounded-full border px-2 py-0.5 font-mono text-[10px] font-medium ${
          ok
            ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-300'
            : 'border-red-500/35 bg-red-500/12 text-red-300'
        }`}
      >
        exit {exitCode}
      </span>
    );
  }
  return null;
}

function formatCommandOutput(tool: ActivityToolItem): string {
  if (tool.resultJson) {
    const parsed = safeJson(tool.resultJson);
    if (parsed) {
      const stdout = typeof parsed.stdout === 'string' ? parsed.stdout : '';
      const stderr = typeof parsed.stderr === 'string' ? parsed.stderr : '';
      const error = typeof parsed.error === 'string' ? parsed.error : '';
      const combined = [stdout, stderr, error].filter((s) => s.length > 0).join('\n');
      if (combined) return combined;
    }
    return tool.resultJson;
  }
  return tool.liveOutput ?? '';
}

export function ToolExpandedView({ tool }: { tool: ActivityToolItem }) {
  const [copied, setCopied] = useState(false);

  if (tool.toolName === 'run_command') {
    const args = safeJson(tool.argsJson);
    const cmd = typeof args?.command === 'string'
      ? args.command
      : typeof args?.CommandLine === 'string'
        ? args.CommandLine
        : tool.argsJson;
    const output = formatCommandOutput(tool);

    const handleCopy = () => {
      void navigator.clipboard.writeText(cmd).then(() => {
        setCopied(true);
        window.setTimeout(() => setCopied(false), 1500);
      });
    };

    return (
      <div className="my-1.5 overflow-hidden rounded-2xl border border-[#262c36] bg-[#0b0f14] text-[11px]">
        <div className="flex items-start justify-between gap-2 border-b border-[#212731] bg-[#131820] px-3 py-2">
          <code className="min-w-0 flex-1 font-mono text-slate-200 whitespace-pre-wrap break-all">
            <span className="mr-1.5 select-none text-emerald-400">$</span>
            {cmd}
          </code>
          <button
            type="button"
            onClick={handleCopy}
            title={copied ? 'Copied command' : 'Copy command'}
            aria-label={copied ? 'Copied command' : 'Copy command'}
            className="shrink-0 rounded-full p-1 text-slate-400 transition hover:bg-[#1f2838] hover:text-slate-100"
          >
            {copied ? (
              <Check className="h-3 w-3 text-emerald-400" />
            ) : (
              <Copy className="h-3 w-3" />
            )}
          </button>
        </div>
        {output && (
          <pre className="max-h-56 overflow-auto px-3 py-2 font-mono text-[11px] leading-relaxed text-slate-300 whitespace-pre-wrap break-words">
            {output}
          </pre>
        )}
      </div>
    );
  }

  return (
    <div className="my-1.5 space-y-1.5 rounded-2xl border border-[#262c36] bg-[#0d1117] p-2.5 text-[11px]">
      <pre className="max-h-36 overflow-auto rounded-xl bg-[#131820] p-2 font-mono text-slate-300">
        {tool.argsJson}
      </pre>
      {(tool.resultJson || tool.liveOutput) && (
        <pre className="max-h-48 overflow-auto rounded-xl bg-[#131820] p-2 font-mono text-slate-300">
          {tool.resultJson ?? tool.liveOutput}
        </pre>
      )}
    </div>
  );
}
