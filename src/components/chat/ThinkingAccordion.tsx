import { useState } from 'react';
import { ChevronDown, ChevronRight, Sparkles } from 'lucide-react';

interface ThinkingAccordionProps {
  reasoning: string;
  isStreaming?: boolean;
}

export function ThinkingAccordion({ reasoning, isStreaming = false }: ThinkingAccordionProps) {
  const [open, setOpen] = useState(false);
  if (!reasoning.trim()) return null;

  return (
    <div className="rounded-lg border border-[#262c36] bg-[#131820]">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        className="flex w-full items-center gap-2 px-3 py-2 text-left text-xs text-slate-400 transition hover:text-slate-200"
      >
        {open ? <ChevronDown className="h-3.5 w-3.5" /> : <ChevronRight className="h-3.5 w-3.5" />}
        <Sparkles className="h-3 w-3 text-violet-400" />
        <span>{isStreaming ? 'Thinking...' : 'Thought process'}</span>
      </button>
      {open && (
        <div className="border-t border-[#262c36] px-3.5 py-2.5 font-mono text-[11.5px] leading-relaxed whitespace-pre-wrap text-slate-400">
          {reasoning}
        </div>
      )}
    </div>
  );
}
