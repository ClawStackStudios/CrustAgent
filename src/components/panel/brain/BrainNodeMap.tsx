import { useState, type KeyboardEvent } from 'react';
import {
  CEREBELLUM_PATH,
  CORTEX_PATH,
  HIPPOCAMPUS_PATH,
  type BrainRegion,
} from './memoryDotLayout';

interface BrainNodeMapProps {
  cortexCount: number;
  hippocampusCount: number;
  dreamRunning: boolean;
  dreamHasReport: boolean;
  activeRegion: BrainRegion | null;
  onSelectRegion: (region: BrainRegion) => void;
}

function onKeyActivate(e: KeyboardEvent, handler: () => void) {
  if (e.key === 'Enter' || e.key === ' ') {
    e.preventDefault();
    handler();
  }
}

export function BrainNodeMap({
  cortexCount,
  hippocampusCount,
  dreamRunning,
  dreamHasReport,
  activeRegion,
  onSelectRegion,
}: BrainNodeMapProps) {
  const [hoveredRegion, setHoveredRegion] = useState<BrainRegion | null>(null);

  const cortexActive = cortexCount > 0;
  const hippoActive = hippocampusCount > 0;
  const cortexLit = hoveredRegion === 'cortex' || activeRegion === 'cortex';
  const hippoLit = hoveredRegion === 'hippocampus' || activeRegion === 'hippocampus';
  const dreamLit = hoveredRegion === 'dream' || activeRegion === 'dream';

  return (
    <div className="relative mx-auto w-full max-w-[340px] select-none">
      <svg
        viewBox="0 0 360 260"
        className="h-auto w-full overflow-visible"
        role="group"
        aria-label="Interactive anatomical memory map"
      >
        <defs>
          <radialGradient id="brain-dream-aura" cx="50%" cy="50%" r="50%">
            <stop offset="0%" stopColor="#c4b5fd" stopOpacity={dreamRunning || dreamLit ? '0.46' : '0.26'} />
            <stop offset="55%" stopColor="#a78bfa" stopOpacity={dreamRunning || dreamLit ? '0.22' : '0.1'} />
            <stop offset="100%" stopColor="#8b5cf6" stopOpacity="0" />
          </radialGradient>
          <radialGradient id="brain-cortex-fill" cx="42%" cy="28%" r="72%">
            <stop offset="0%" stopColor="#38bdf8" stopOpacity={cortexLit ? '0.3' : cortexActive ? '0.22' : '0.09'} />
            <stop offset="65%" stopColor="#10b981" stopOpacity={cortexLit ? '0.22' : cortexActive ? '0.14' : '0.05'} />
            <stop offset="100%" stopColor="#0f172a" stopOpacity="0.6" />
          </radialGradient>
          <radialGradient id="brain-hippo-fill" cx="50%" cy="45%" r="60%">
            <stop offset="0%" stopColor="#a78bfa" stopOpacity={hippoLit ? '0.48' : hippoActive ? '0.34' : '0.14'} />
            <stop offset="65%" stopColor="#22d3ee" stopOpacity={hippoLit ? '0.28' : hippoActive ? '0.18' : '0.07'} />
            <stop offset="100%" stopColor="#0f172a" stopOpacity="0.35" />
          </radialGradient>
        </defs>

        {/* Section 3: REM / Dream breathing halo cloud */}
        <g
          role="button"
          tabIndex={0}
          aria-label="Open REM Dream cloud drawer"
          onClick={() => onSelectRegion('dream')}
          onKeyDown={(e) => onKeyActivate(e, () => onSelectRegion('dream'))}
          onMouseEnter={() => setHoveredRegion('dream')}
          onMouseLeave={() => setHoveredRegion(null)}
          className="cursor-pointer outline-none"
        >
          <g className="brain-breathe">
            <ellipse cx="268" cy="64" rx="74" ry="44" fill="url(#brain-dream-aura)" />
            <ellipse cx="304" cy="96" rx="44" ry="32" fill="url(#brain-dream-aura)" />
            <ellipse cx="222" cy="40" rx="52" ry="26" fill="url(#brain-dream-aura)" />
          </g>
          <path
            d="M 252 38 C 266 26, 294 28, 306 44 C 324 46, 336 64, 326 82 C 334 94, 328 112, 312 116"
            fill="none"
            stroke="#c4b5fd"
            strokeDasharray="4 4"
            strokeOpacity={dreamLit ? 0.85 : dreamHasReport || dreamRunning ? 0.42 : 0.2}
            strokeWidth={dreamLit || dreamRunning ? 1.9 : 1.2}
            className="transition-all duration-300"
          />
          <text
            x="292"
            y="26"
            textAnchor="middle"
            className={`text-[9px] font-medium uppercase tracking-[0.14em] transition-colors ${
              dreamLit ? 'fill-violet-200' : 'fill-violet-300/80'
            }`}
          >
            {dreamRunning ? 'REM · Active' : 'REM · Dream'}
          </text>
        </g>

        {/* Grounding cerebellum + brain stem hint */}
        <path d={CEREBELLUM_PATH} fill="#111827" fillOpacity="0.65" stroke="#334155" strokeOpacity="0.45" strokeWidth="1" />
        <path
          d="M 248 180 C 260 179, 272 183, 279 190 M 244 190 C 258 190, 270 194, 276 200"
          fill="none"
          stroke="#475569"
          strokeOpacity="0.35"
          strokeWidth="0.9"
          strokeLinecap="round"
        />
        <path d="M 218 182 C 218 202, 224 218, 232 232" fill="none" stroke="#334155" strokeOpacity="0.45" strokeWidth="7" strokeLinecap="round" />

        {/* Section 1: Neocortex outer dome */}
        <g
          role="button"
          tabIndex={0}
          aria-label={`Open Neocortex Long-Term drawer (${cortexCount} entries)`}
          onClick={() => onSelectRegion('cortex')}
          onKeyDown={(e) => onKeyActivate(e, () => onSelectRegion('cortex'))}
          onMouseEnter={() => setHoveredRegion('cortex')}
          onMouseLeave={() => setHoveredRegion(null)}
          className="cursor-pointer outline-none"
        >
          <path
            d={CORTEX_PATH}
            fill="url(#brain-cortex-fill)"
            stroke={cortexLit ? '#6ee7b7' : cortexActive ? '#34d399' : '#334155'}
            strokeOpacity={cortexLit ? 0.95 : cortexActive ? 0.6 : 0.5}
            strokeWidth={cortexLit ? 2.1 : 1.4}
            className="transition-all duration-200"
          />
          <g fill="none" stroke="#7dd3fc" strokeOpacity={cortexLit ? 0.3 : cortexActive ? 0.18 : 0.09} strokeWidth="1.05" strokeLinecap="round">
            <path d="M 96 112 C 112 96, 134 94, 150 100" />
            <path d="M 122 68 C 148 70, 166 58, 184 56" />
            <path d="M 192 54 C 208 68, 226 68, 246 66" />
            <path d="M 222 86 C 244 88, 260 100, 272 118" />
            <path d="M 88 140 C 102 132, 114 136, 122 146" />
            <path d="M 238 134 C 254 138, 268 144, 276 146" />
          </g>
          <text
            x="166"
            y="84"
            textAnchor="middle"
            className={`text-[10px] font-semibold uppercase tracking-[0.14em] transition-colors ${
              cortexLit ? 'fill-emerald-100' : 'fill-emerald-200/80'
            }`}
          >
            Neocortex
          </text>
          <text
            x="166"
            y="98"
            textAnchor="middle"
            className="fill-slate-300/75 font-mono text-[9px]"
          >
            {cortexCount} long-term
          </text>
        </g>

        {/* Section 2: Hippocampus inner curved arch */}
        <g
          role="button"
          tabIndex={0}
          aria-label={`Open Hippocampus Story drawer (${hippocampusCount} items)`}
          onClick={() => onSelectRegion('hippocampus')}
          onKeyDown={(e) => onKeyActivate(e, () => onSelectRegion('hippocampus'))}
          onMouseEnter={() => setHoveredRegion('hippocampus')}
          onMouseLeave={() => setHoveredRegion(null)}
          className="cursor-pointer outline-none"
        >
          <path
            d={HIPPOCAMPUS_PATH}
            fill="url(#brain-hippo-fill)"
            stroke={hippoLit ? '#c4b5fd' : hippoActive ? '#a78bfa' : '#475569'}
            strokeOpacity={hippoLit ? 0.98 : hippoActive ? 0.72 : 0.48}
            strokeWidth={hippoLit ? 2.1 : 1.35}
            className="transition-all duration-200"
          />
          <text
            x="178"
            y="148"
            textAnchor="middle"
            className={`text-[9.5px] font-semibold uppercase tracking-[0.12em] transition-colors ${
              hippoLit ? 'fill-violet-100' : 'fill-violet-200/85'
            }`}
          >
            Hippocampus
          </text>
          <text
            x="178"
            y="161"
            textAnchor="middle"
            className="fill-cyan-200/80 font-mono text-[8.5px]"
          >
            {hippocampusCount} story
          </text>
        </g>
      </svg>
    </div>
  );
}
