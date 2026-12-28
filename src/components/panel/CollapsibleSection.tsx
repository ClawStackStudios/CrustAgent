import type { ReactNode } from 'react';
import { ChevronDown, ChevronRight } from 'lucide-react';

interface CollapsibleSectionProps {
  title: string;
  count?: number;
  open: boolean;
  onToggle: () => void;
  headerExtra?: ReactNode;
  summary?: ReactNode;
  children: ReactNode;
}

export function CollapsibleSection({
  title,
  count,
  open,
  onToggle,
  headerExtra,
  summary,
  children,
}: CollapsibleSectionProps) {
  return (
    <section className="mb-2.5 overflow-hidden rounded-xl border border-[#242c3a] bg-[#151c28]/80 shadow-[0_1px_2px_rgba(0,0,0,0.2)] last:mb-0">
      <div className="group flex items-center justify-between gap-2 bg-[#18202e]/60 px-3 py-2">
        <div className="flex min-w-0 items-center gap-1.5">
          <button
            type="button"
            onClick={onToggle}
            aria-expanded={open}
            className="inline-flex min-w-0 items-baseline gap-1.5 text-left text-[12px] font-medium tracking-[0.01em] text-slate-200 transition hover:text-white"
          >
            <span className="truncate">{title}</span>
            {typeof count === 'number' && (
              <span className="inline-flex h-[18px] min-w-[20px] items-center justify-center rounded-md border border-[#2a3446] bg-[#111722] px-1.5 font-mono text-[10px] font-medium text-slate-300">
                {count}
              </span>
            )}
            {open ? (
              <ChevronDown className="h-3.5 w-3.5 shrink-0 self-center text-slate-400 opacity-0 transition-opacity group-hover:opacity-100 group-focus-within:opacity-100" />
            ) : (
              <ChevronRight className="h-3.5 w-3.5 shrink-0 self-center text-slate-400 opacity-100" />
            )}
          </button>
          {headerExtra}
        </div>
        {summary && <div className="shrink-0">{summary}</div>}
      </div>

      {open && <div className="border-t border-[#242c3a]/70 px-3 py-2.5">{children}</div>}
    </section>
  );
}
