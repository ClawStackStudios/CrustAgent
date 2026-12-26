import { useState, type KeyboardEvent } from 'react';
import {
  CEREBELLUM_PATH,
  CORTEX_PATH,
  HIPPOCAMPUS_PATH,
  type BrainRegion,
  type MemoryDot,
} from './memoryDotLayout';

interface BrainNodeMapProps {
  cortexDots: MemoryDot[];
  cortexOverflow: number;
  hippocampusDots: MemoryDot[];
  hippocampusOverflow: number;
  dreamRunning: boolean;
  dreamHasReport: boolean;
  activeRegion: BrainRegion | null;
  onSelectRegion: (region: BrainRegion, dotId?: string) => void;
}

function onKeyActivate(e: KeyboardEvent, handler: () => void) {
  if (e.key === 'Enter' || e.key === ' ') {
    e.preventDefault();
    handler();
  }
}

export function BrainNodeMap({
  cortexDots,
  cortexOverflow,
  hippocampusDots,
  hippocampusOverflow,
  dreamRunning,
  dreamHasReport,
  activeRegion,
  onSelectRegion,
}: BrainNodeMapProps) {
  const [hoveredDot, setHoveredDot] = useState<MemoryDot | null>(null);
  const [hoveredRegion, setHoveredRegion] = useState<BrainRegion | null>(null);

  const cortexActive = cortexDots.length > 0;
  const hippoActive = hippocampusDots.length > 0;

  return (
    <div className="relative mx-auto w-full max-w-[340px] select-none">
      {/* Floating dot preview tooltip (HTML layer, never clipped by SVG) */}
      {hoveredDot && (
        <div
          className="pointer-events-none absolute z-20 max-w-[200px] -translate-x-1/2 -translate-y-full rounded-xl border border-[#2f394a] bg-[#0f1622]/95 px-2.5 py-1.5 shadow-lg backdrop-blur-md"
          style={{
            left: `${Math.min(82, Math.max(18, (hoveredDot.x / 360) * 100))}%`,
            top: `${Math.max(10, (hoveredDot.y / 260) * 100 - 4)}%`,
          }}
        >
          <p className="truncate text-[11px] font-medium text-slate-100">{hoveredDot.label}</p>
          <p className="mt-0.5 text-[9px] uppercase tracking-wider text-slate-400">
            {hoveredDot.sublabel}
          </p>
        </div>
      )}

      <svg
        viewBox="0 0 360 260"
        className="h-auto w-full overflow-visible"
        role="group"
        aria-label="Interactive anatomical memory map"
      >
        <defs>
          <radialGradient id="brain-dream-aura" cx="50%" cy="50%" r="50%">
            <stop offset="0%" stopColor="#c4b5fd" stopOpacity={dreamRunning ? '0.42' : '0.26'} />
            <stop offset="55%" stopColor="#a78bfa" stopOpacity={dreamRunning ? '0.2' : '0.1'} />
            <stop offset="100%" stopColor="#8b5cf6" stopOpacity="0" />
          </radialGradient>
          <radialGradient id="brain-cortex-fill" cx="42%" cy="28%" r="72%">
            <stop offset="0%" stopColor="#38bdf8" stopOpacity={cortexActive ? '0.2' : '0.07'} />
            <stop offset="65%" stopColor="#10b981" stopOpacity={cortexActive ? '0.14' : '0.04'} />
            <stop offset="100%" stopColor="#0f172a" stopOpacity="0.6" />
          </radialGradient>
          <radialGradient id="brain-hippo-fill" cx="50%" cy="45%" r="60%">
            <stop offset="0%" stopColor="#a78bfa" stopOpacity={hippoActive ? '0.36' : '0.12'} />
            <stop offset="65%" stopColor="#22d3ee" stopOpacity={hippoActive ? '0.2' : '0.06'} />
            <stop offset="100%" stopColor="#0f172a" stopOpacity="0.35" />
          </radialGradient>
          <filter id="brain-soft-glow" x="-40%" y="-40%" width="180%" height="180%">
            <feGaussianBlur stdDeviation="2.4" result="blur" />
            <feMerge>
              <feMergeNode in="blur" />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
        </defs>

        {/* REM / Dream breathing halo cloud */}
        <g
          role="button" tabIndex={0} aria-label="Open REM Dream cloud drawer"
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
            fill="none" stroke="#c4b5fd" strokeDasharray="4 4"
            strokeOpacity={hoveredRegion === 'dream' || activeRegion === 'dream' ? 0.65 : dreamHasReport || dreamRunning ? 0.35 : 0.16}
            strokeWidth={dreamRunning ? 1.8 : 1.2}
            className="transition-all duration-300"
          />
          <text x="292" y="26" textAnchor="middle" className="fill-violet-300/80 text-[9px] font-medium uppercase tracking-[0.14em]">
            {dreamRunning ? 'REM · Active' : 'REM · Dream'}
          </text>
        </g>

        {/* Grounding cerebellum + brain stem hint */}
        <path d={CEREBELLUM_PATH} fill="#111827" fillOpacity="0.65" stroke="#334155" strokeOpacity="0.45" strokeWidth="1" />
        <path
          d="M 248 180 C 260 179, 272 183, 279 190 M 244 190 C 258 190, 270 194, 276 200"
          fill="none" stroke="#475569" strokeOpacity="0.35" strokeWidth="0.9" strokeLinecap="round"
        />
        <path d="M 218 182 C 218 202, 224 218, 232 232" fill="none" stroke="#334155" strokeOpacity="0.45" strokeWidth="7" strokeLinecap="round" />

        {/* Neocortex outer dome */}
        <g
          role="button" tabIndex={0}
          aria-label={`Open Neocortex Long-Term drawer (${cortexDots.length + cortexOverflow} entries)`}
          onClick={() => onSelectRegion('cortex')}
          onKeyDown={(e) => onKeyActivate(e, () => onSelectRegion('cortex'))}
          onMouseEnter={() => setHoveredRegion('cortex')}
          onMouseLeave={() => setHoveredRegion(null)}
          className="cursor-pointer outline-none"
        >
          <path
            d={CORTEX_PATH} fill="url(#brain-cortex-fill)"
            stroke={cortexActive ? '#34d399' : '#334155'}
            strokeOpacity={hoveredRegion === 'cortex' || activeRegion === 'cortex' ? 0.9 : cortexActive ? 0.55 : 0.5}
            strokeWidth={hoveredRegion === 'cortex' || activeRegion === 'cortex' ? 1.9 : 1.35}
            className="transition-all duration-200"
          />
          <g fill="none" stroke="#7dd3fc" strokeOpacity={cortexActive ? 0.17 : 0.08} strokeWidth="1.05" strokeLinecap="round">
            <path d="M 96 112 C 112 96, 134 94, 150 100" />
            <path d="M 122 68 C 148 70, 166 58, 184 56" />
            <path d="M 192 54 C 208 68, 226 68, 246 66" />
            <path d="M 222 86 C 244 88, 260 100, 272 118" />
            <path d="M 88 140 C 102 132, 114 136, 122 146" />
            <path d="M 238 134 C 254 138, 268 144, 276 146" />
          </g>
        </g>

        {/* Hippocampus inner curved arch */}
        <g
          role="button" tabIndex={0}
          aria-label={`Open Hippocampus Story drawer (${hippocampusDots.length + hippocampusOverflow} items)`}
          onClick={() => onSelectRegion('hippocampus')}
          onKeyDown={(e) => onKeyActivate(e, () => onSelectRegion('hippocampus'))}
          onMouseEnter={() => setHoveredRegion('hippocampus')}
          onMouseLeave={() => setHoveredRegion(null)}
          className="cursor-pointer outline-none"
        >
          <path
            d={HIPPOCAMPUS_PATH} fill="url(#brain-hippo-fill)"
            stroke={hippoActive ? '#a78bfa' : '#475569'}
            strokeOpacity={hoveredRegion === 'hippocampus' || activeRegion === 'hippocampus' ? 0.95 : hippoActive ? 0.65 : 0.45}
            strokeWidth={hoveredRegion === 'hippocampus' || activeRegion === 'hippocampus' ? 1.8 : 1.25}
            className="transition-all duration-200"
          />
        </g>

        {/* Real memory dots */}
        <g filter="url(#brain-soft-glow)">
          {cortexDots.map((dot) => (
            <MemoryDotNode
              key={`c-${dot.id}`}
              dot={dot}
              color="#34d399"
              ringColor="#7dd3fc"
              onHover={setHoveredDot}
              onClick={() => onSelectRegion('cortex', dot.id)}
            />
          ))}
          {hippocampusDots.map((dot) => (
            <MemoryDotNode
              key={`h-${dot.id}`}
              dot={dot}
              color={dot.kind === 'chapter' ? '#c4b5fd' : '#22d3ee'}
              ringColor="#a78bfa"
              onHover={setHoveredDot}
              onClick={() => onSelectRegion('hippocampus', dot.id)}
            />
          ))}
        </g>

        {/* Subtle overflow indicators */}
        {cortexOverflow > 0 && (
          <text x="158" y="34" textAnchor="middle" className="fill-emerald-300/80 font-mono text-[9px]">
            +{cortexOverflow} more
          </text>
        )}
        {hippocampusOverflow > 0 && (
          <text x="180" y="198" textAnchor="middle" className="fill-violet-300/80 font-mono text-[9px]">
            +{hippocampusOverflow} more
          </text>
        )}
      </svg>
    </div>
  );
}

function MemoryDotNode({
  dot,
  color,
  ringColor,
  onHover,
  onClick,
}: {
  dot: MemoryDot;
  color: string;
  ringColor: string;
  onHover: (dot: MemoryDot | null) => void;
  onClick: () => void;
}) {
  return (
    <g
      role="button"
      tabIndex={0}
      aria-label={`${dot.sublabel ?? dot.kind}: ${dot.label}`}
      onClick={(e) => {
        e.stopPropagation();
        onClick();
      }}
      onKeyDown={(e) => onKeyActivate(e, onClick)}
      onMouseEnter={() => onHover(dot)}
      onMouseLeave={() => onHover(null)}
      className="cursor-pointer outline-none"
    >
      {dot.isNewest && (
        <circle
          cx={dot.x}
          cy={dot.y}
          r={dot.radius + 3.2}
          fill="none"
          stroke={ringColor}
          strokeWidth="1.2"
          className="brain-dot-pulse"
        />
      )}
      <circle cx={dot.x} cy={dot.y} r={dot.radius + 4} fill="transparent" />
      <circle cx={dot.x} cy={dot.y} r={dot.radius} fill={color} fillOpacity="0.92" />
      <circle cx={dot.x - 1} cy={dot.y - 1} r={dot.radius * 0.34} fill="#f8fafc" fillOpacity="0.7" />
    </g>
  );
}
