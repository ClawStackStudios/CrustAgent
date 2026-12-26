import { useMemo, useState } from 'react';
import { ChevronDown, ChevronRight, Sparkles } from 'lucide-react';
import { MarkdownView } from '../shared/MarkdownView';

interface ThinkingAccordionProps {
  reasoning: string;
  isStreaming?: boolean;
}

function buildInlinePreview(reasoning: string, isStreaming: boolean): string {
  const lines = reasoning
    .split('\n')
    .map((line) => line.replace(/^[#>*\-`\s]+/, '').trim())
    .filter((line) => line.length > 0);
  if (lines.length === 0) return '';
  const candidate = isStreaming ? lines[lines.length - 1] : lines[0];
  return candidate.length > 96 ? `${candidate.slice(0, 95).trimEnd()}…` : candidate;
}

export function ThinkingAccordion({ reasoning, isStreaming = false }: ThinkingAccordionProps) {
  const [open, setOpen] = useState(false);

  const preview = useMemo(
    () => buildInlinePreview(reasoning, isStreaming),
    [reasoning, isStreaming],
  );

  if (!reasoning.trim()) return null;

  return (
    <div className="py-0.5">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        aria-expanded={open}
        className="group/think -ml-2 flex max-w-full items-center gap-1.5 rounded-full px-2 py-1 text-left text-xs text-slate-400 transition hover:bg-[#161b22]/80 hover:text-slate-200"
      >
        {open ? (
          <ChevronDown className="h-3.5 w-3.5 shrink-0 text-slate-500 transition group-hover/think:text-slate-300" />
        ) : (
          <ChevronRight className="h-3.5 w-3.5 shrink-0 text-slate-500 transition group-hover/think:text-slate-300" />
        )}
        <Sparkles
          className={`h-3 w-3 shrink-0 text-violet-400 ${isStreaming ? 'animate-pulse' : ''}`}
        />
        <span className={`shrink-0 font-medium ${isStreaming ? 'text-violet-200/90' : 'text-slate-400 group-hover/think:text-slate-200'}`}>
          {isStreaming ? 'Thinking…' : 'Thought process'}
        </span>
        {!open && preview && (
          <span className="truncate text-[11.5px] font-normal text-slate-500">
            {preview}
          </span>
        )}
      </button>

      {open && (
        <div className="mt-1 ml-2 border-l border-violet-500/30 pb-1 pl-3.5 text-[12.5px] leading-relaxed text-slate-400 [&_p]:text-slate-400 [&_li]:text-slate-400">
          <MarkdownView content={reasoning} isStreaming={isStreaming} />
        </div>
      )}
    </div>
  );
}
