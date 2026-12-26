import type { BrainRegion } from './memoryDotLayout';

export interface RegionVibe {
  title: string;
  kicker: string;
  subtitle: string;
  pillLabel: string;
  dot: string;
  backdropClass: string;
  shellClass: string;
  auraStyle: string;
  pillActiveClass: string;
  searchPlaceholder: string;
}

export const REGION_VIBES: Record<BrainRegion, RegionVibe> = {
  hippocampus: {
    title: 'Hippocampus',
    kicker: 'Episodic Memories',
    subtitle: 'Recent session trail, chapters & working observations',
    pillLabel: 'Memories',
    dot: 'bg-cyan-400 shadow-[0_0_10px_rgba(34,211,238,0.85)]',
    backdropClass: 'bg-[#080d18]/68 backdrop-blur-sm',
    shellClass:
      'border-violet-400/28 bg-[#0f1523]/88 shadow-[0_28px_80px_rgba(2,6,23,0.78),0_0_60px_rgba(167,139,250,0.12),inset_0_1px_0_rgba(255,255,255,0.08)]',
    auraStyle:
      'radial-gradient(ellipse 70% 42% at 50% 0%, rgba(167,139,250,0.22), rgba(34,211,238,0.08) 48%, transparent 78%)',
    pillActiveClass: 'bg-violet-500/22 text-violet-100 ring-1 ring-violet-400/35',
    searchPlaceholder: 'Filter chapters & memory entries…',
  },
  cortex: {
    title: 'Neocortex',
    kicker: 'Long-Term Knowledge',
    subtitle: 'Crystallized invariants distilled across sessions',
    pillLabel: 'Long-Term',
    dot: 'bg-emerald-400 shadow-[0_0_10px_rgba(52,211,153,0.85)]',
    backdropClass: 'bg-[#060d12]/72 backdrop-blur-sm',
    shellClass:
      'border-emerald-400/25 bg-[#0c141a]/92 shadow-[0_28px_80px_rgba(2,6,23,0.82),0_0_52px_rgba(52,211,153,0.09),inset_0_1px_0_rgba(255,255,255,0.07)]',
    auraStyle:
      'radial-gradient(ellipse 68% 36% at 50% 0%, rgba(52,211,153,0.18), rgba(56,189,248,0.07) 48%, transparent 78%)',
    pillActiveClass: 'bg-emerald-500/20 text-emerald-100 ring-1 ring-emerald-400/35',
    searchPlaceholder: 'Filter long-term invariants…',
  },
  dream: {
    title: 'REM · Dream Cloud',
    kicker: 'Offline Synthesis',
    subtitle: 'Patterns drifting together across sessions into proposals',
    pillLabel: 'Dream',
    dot: 'bg-violet-300 shadow-[0_0_12px_rgba(196,181,253,0.95)]',
    backdropClass: 'bg-[#0a0818]/70 backdrop-blur-md',
    shellClass:
      'border-violet-300/30 bg-[#120f24]/82 shadow-[0_32px_90px_rgba(6,4,20,0.85),0_0_84px_rgba(196,181,253,0.16),inset_0_1px_0_rgba(233,213,255,0.14)]',
    auraStyle:
      'radial-gradient(ellipse 78% 48% at 50% -4%, rgba(196,181,253,0.28), rgba(129,140,248,0.12) 45%, transparent 78%)',
    pillActiveClass: 'bg-violet-300/22 text-violet-50 ring-1 ring-violet-300/40',
    searchPlaceholder: '',
  },
};
