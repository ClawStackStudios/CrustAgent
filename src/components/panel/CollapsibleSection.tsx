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
    <section className="border-b border-[#1d222b] py-2.5 last:border-b-0">
      <div className="flex items-center justify-between gap-2">
        <div className="flex min-w-0 items-center gap-1.5">
          <button
            type="button"
            onClick={onToggle}
            aria-expanded={open}
            className="inline-flex min-w-0 items-center gap-1.5 text-left text-[12px] font-medium text-slate-300 transition hover:text-slate-100"
          >
            <span className="truncate">{title}</span>
            {typeof count === 'number' && (
              <span className="inline-flex h-4 min-w-[18px] items-center justify-center rounded bg-[#1d232d] px-1 font-mono text-[10px] text-slate-300">
                {count}
              </span>
            )}
            {open ? (
              <ChevronDown className="h-3.5 w-3.5 shrink-0 text-slate-500" />
            ) : (
              <ChevronRight className="h-3.5 w-3.5 shrink-0 text-slate-500" />
            )}
          </button>
          {headerExtra}
        </div>
        {summary && <div className="shrink-0">{summary}</div>}
      </div>

      {open && <div className="mt-2">{children}</div>}
    </section>
  );
}
