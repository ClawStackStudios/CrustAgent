import type { ReactNode } from 'react';

type Tone = 'cyan' | 'emerald' | 'amber' | 'violet' | 'red' | 'slate';

const TONE_CLASSES: Record<Tone, string> = {
  cyan: 'border-sky-400/30 bg-sky-500/10 text-sky-300',
  emerald: 'border-emerald-400/30 bg-emerald-500/10 text-emerald-300',
  amber: 'border-amber-400/30 bg-amber-500/15 text-amber-300',
  violet: 'border-violet-400/30 bg-violet-500/15 text-violet-300',
  red: 'border-red-400/30 bg-red-500/15 text-red-300',
  slate: 'border-[#262c36] bg-[#161b22] text-slate-300',
};

interface StatusPillProps {
  tone?: Tone;
  children: ReactNode;
  className?: string;
}

export function StatusPill({ tone = 'slate', children, className = '' }: StatusPillProps) {
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-md border px-1.5 py-0.5 text-[11px] font-medium leading-4 ${TONE_CLASSES[tone]} ${className}`}
    >
      {children}
    </span>
  );
}
