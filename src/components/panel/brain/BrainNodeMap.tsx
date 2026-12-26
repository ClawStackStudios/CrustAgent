import { useState, type KeyboardEvent } from 'react';
import type { BrainRegion } from './memoryDotLayout';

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
  const focusRegion = activeRegion ?? hoveredRegion;

  const regionOpacity = (region: BrainRegion) =>
    !focusRegion || focusRegion === region ? 'opacity-100' : 'opacity-35';
  const isLit = (region: BrainRegion) => focusRegion === region;

  return (
    <div className="relative mx-auto w-full max-w-[400px] select-none">
      <svg
        viewBox="0 0 420 300"
        className="h-auto w-full overflow-visible"
        role="group"
        aria-label="Interactive lateral side-profile human brain showing Neocortex, Hippocampus, and REM Dream Cloud regions"
      >
        <defs>
          <radialGradient id="brain-ambient-aura" cx="50%" cy="46%" r="44%">
            <stop offset="0%" stopColor="#38bdf8" stopOpacity="0.09" />
            <stop offset="55%" stopColor="#a78bfa" stopOpacity="0.05" />
            <stop offset="100%" stopColor="#0d1117" stopOpacity="0" />
          </radialGradient>
          <linearGradient id="brain-neo-fill" x1="15%" y1="10%" x2="88%" y2="85%">
            <stop offset="0%" stopColor="#142329" />
            <stop offset="55%" stopColor="#151e28" />
            <stop offset="100%" stopColor="#171b26" />
          </linearGradient>
          <linearGradient id="brain-neo-stroke" x1="10%" y1="5%" x2="90%" y2="85%">
            <stop offset="0%" stopColor="#34d399" stopOpacity={cortexCount > 0 ? '0.82' : '0.45'} />
            <stop offset="55%" stopColor="#38bdf8" stopOpacity={cortexCount > 0 ? '0.68' : '0.38'} />
            <stop offset="100%" stopColor="#34d399" stopOpacity={cortexCount > 0 ? '0.52' : '0.3'} />
          </linearGradient>
          <linearGradient id="brain-hippo-grad" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stopColor="#a78bfa" />
            <stop offset="100%" stopColor="#22d3ee" />
          </linearGradient>
          <radialGradient id="brain-dream-mist-1" cx="50%" cy="50%" r="50%">
            <stop offset="0%" stopColor="#c4b5fd" stopOpacity={dreamRunning ? '0.46' : '0.34'} />
            <stop offset="48%" stopColor="#a78bfa" stopOpacity={dreamRunning ? '0.24' : '0.16'} />
            <stop offset="100%" stopColor="#0d1117" stopOpacity="0" />
          </radialGradient>
          <radialGradient id="brain-dream-mist-2" cx="45%" cy="50%" r="50%">
            <stop offset="0%" stopColor="#ddd6fe" stopOpacity="0.28" />
            <stop offset="60%" stopColor="#818cf8" stopOpacity="0.10" />
            <stop offset="100%" stopColor="#0d1117" stopOpacity="0" />
          </radialGradient>
          <filter id="brain-soft-glow" x="-30%" y="-30%" width="160%" height="160%">
            <feGaussianBlur stdDeviation="4.5" result="blur" />
            <feMerge>
              <feMergeNode in="blur" />
              <feMergeNode in="SourceGraphic" />
            </feMerge>
          </filter>
          <filter id="brain-mist-blur" x="-40%" y="-40%" width="180%" height="180%">
            <feGaussianBlur stdDeviation="8" />
          </filter>
        </defs>

        <ellipse cx="206" cy="154" rx="145" ry="112" fill="url(#brain-ambient-aura)" />

        {/* Subtle anatomical grounding: brain stem + pons + cerebellum folia */}
        <g pointerEvents="none">
          <path
            d="M210,206 C212,216 218,225 224,236 C229,246 232,262 230,278 L209,278 C208,262 204,248 197,236 C192,226 189,215 190,206 Z"
            fill="#121821" stroke="rgba(148, 163, 184, 0.22)" strokeWidth="1.1"
          />
          <path d="M196,216 C203,221 212,221 218,217" fill="none" stroke="rgba(148, 163, 184, 0.14)" strokeWidth="0.9" />
          <path d="M206,238 C213,240 219,239 224,237" fill="none" stroke="rgba(148, 163, 184, 0.12)" strokeWidth="0.85" />
          <path d="M214,248 L216,274" fill="none" stroke="rgba(148, 163, 184, 0.10)" strokeWidth="0.8" />
          <path
            d="M220,201 C234,200 250,198 263,204 C274,210 279,221 275,232 C271,243 257,248 242,247 C229,246 219,239 216,228 C213,218 214,207 220,201 Z"
            fill="#131a24" stroke="rgba(148, 163, 184, 0.26)" strokeWidth="1.15"
          />
          <g fill="none" stroke="rgba(148, 163, 184, 0.20)" strokeWidth="0.8" strokeLinecap="round">
            <path d="M222,208 C236,204 252,205 266,210" />
            <path d="M219,214 C236,209 255,210 271,216" />
            <path d="M218,220 C237,215 256,216 273,222" />
            <path d="M219,226 C237,222 255,222 271,228" />
            <path d="M222,232 C238,229 254,229 267,234" />
            <path d="M228,238 C240,236 252,236 261,239" />
            <path d="M236,243 C244,242 251,242 256,243" />
          </g>
        </g>

        {/* Region 3: REM / Dream Cloud */}
        <g
          role="button" tabIndex={0} aria-label="Open REM Dream cloud drawer"
          onClick={() => onSelectRegion('dream')}
          onKeyDown={(e) => onKeyActivate(e, () => onSelectRegion('dream'))}
          onMouseEnter={() => setHoveredRegion('dream')}
          onMouseLeave={() => setHoveredRegion(null)}
          className={`cursor-pointer outline-none transition-opacity duration-300 ${regionOpacity('dream')}`}
        >
          <g className="brain-breathe">
            <ellipse cx="256" cy="96" rx="58" ry="38" fill="url(#brain-dream-mist-1)" filter="url(#brain-mist-blur)" />
            <ellipse cx="282" cy="118" rx="42" ry="29" fill="url(#brain-dream-mist-2)" filter="url(#brain-mist-blur)" />
            <ellipse cx="238" cy="76" rx="36" ry="22" fill="url(#brain-dream-mist-2)" filter="url(#brain-mist-blur)" />
            <path
              d="M212,72 C240,56 279,61 301,85 C315,100 321,122 316,143"
              fill="none" stroke="#c4b5fd"
              strokeOpacity={isLit('dream') ? 0.8 : dreamHasReport || dreamRunning ? 0.55 : 0.35}
              strokeWidth={isLit('dream') || dreamRunning ? 1.5 : 1.15}
              strokeDasharray="3 4" strokeLinecap="round"
            />
            <path d="M224,63 C256,49 294,58 311,88" fill="none" stroke="#ddd6fe" strokeOpacity="0.28" strokeWidth="0.9" strokeLinecap="round" />
          </g>
          <circle cx="294" cy="84" r={isLit('dream') ? 3 : 2.2} fill="#c4b5fd" opacity={isLit('dream') ? 1 : 0.85} />
          <polyline points="294,84 320,58 334,58" fill="none" stroke="#c4b5fd" strokeOpacity={isLit('dream') ? 1 : 0.6} strokeWidth={isLit('dream') ? 1.3 : 0.9} strokeLinecap="round" strokeLinejoin="round" />
          <text x="338" y="55" className="fill-slate-100 text-[11px] font-semibold">REM · Dream</text>
          <text x="338" y="68" className="fill-slate-400 text-[9.5px]">{dreamRunning ? 'Dreaming…' : dreamHasReport ? 'Report ready' : 'Synthesis'}</text>
        </g>

        {/* Region 1: Neocortex (Outer folded dome) */}
        <g
          role="button" tabIndex={0} aria-label={`Open Neocortex Long-Term drawer (${cortexCount} entries)`}
          onClick={() => onSelectRegion('cortex')}
          onKeyDown={(e) => onKeyActivate(e, () => onSelectRegion('cortex'))}
          onMouseEnter={() => setHoveredRegion('cortex')}
          onMouseLeave={() => setHoveredRegion(null)}
          className={`cursor-pointer outline-none transition-opacity duration-300 ${regionOpacity('cortex')}`}
        >
          <path
            d="M120,174 C106,169 98,156 99,141 C99,124 106,105 120,91 C135,76 157,66 184,63 C214,60 245,65 270,80 C292,94 307,118 310,145 C312,165 304,185 289,196 C277,204 263,205 247,201 C234,198 220,198 206,204 C191,210 171,212 153,207 C136,202 124,189 120,174 Z"
            fill="url(#brain-neo-fill)"
            stroke={isLit('cortex') ? '#34d399' : 'url(#brain-neo-stroke)'}
            strokeWidth={isLit('cortex') ? 2.1 : 1.65}
            strokeLinejoin="round"
            style={isLit('cortex') ? { filter: 'drop-shadow(0 0 12px rgba(52,211,153,0.32))' } : undefined}
          />
          <g fill="none" stroke="#38bdf8" strokeOpacity={isLit('cortex') ? 0.78 : cortexCount > 0 ? 0.36 : 0.2} strokeWidth="1.15" strokeLinecap="round" className="transition-all duration-300">
            <path d="M129,171 C150,165 173,157 198,147 C216,140 232,135 248,131" strokeOpacity={isLit('cortex') ? 0.9 : 0.46} strokeWidth="1.4" />
            <path d="M210,65 C206,84 201,103 196,121 C193,131 190,141 186,151" />
            <path d="M182,66 C179,82 175,98 168,113" />
            <path d="M122,126 C137,116 154,113 171,118" />
            <path d="M132,96 C146,88 162,88 176,94" />
            <path d="M111,148 C126,138 144,135 161,139" />
            <path d="M150,142 C156,149 161,155 164,162" />
            <path d="M133,120 C137,128 139,136 138,144" />
            <path d="M161,91 C160,101 157,108 153,115" />
            <path d="M108,162 C117,156 127,153 136,154" />
            <path d="M236,69 C231,84 227,99 221,114 C218,121 213,128 207,134" />
            <path d="M259,78 C252,93 246,108 238,121" />
            <path d="M215,96 C230,93 246,96 261,105" />
            <path d="M233,114 C249,112 266,115 282,124" />
            <path d="M279,95 C274,110 272,124 273,139" />
            <path d="M265,137 C280,136 294,142 305,153" />
            <path d="M258,158 C275,157 291,163 301,175" />
            <path d="M266,178 C276,179 285,183 292,189" />
            <path d="M289,116 C284,126 284,136 288,145" />
            <path d="M142,185 C163,178 186,171 212,163 C227,158 240,155 253,154" />
            <path d="M158,198 C178,192 199,185 221,178 C236,173 249,172 261,174" />
            <path d="M196,170 C200,178 203,185 204,193" />
            <path d="M229,160 C232,168 233,175 231,182" />
            <path d="M170,177 C173,184 174,190 172,197" />
          </g>
          <path d="M124,93 C142,76 168,66 198,64 C224,63 248,68 268,81" fill="none" stroke="#34d399" strokeOpacity="0.55" strokeWidth="1.3" strokeLinecap="round" />
          <circle cx="148" cy="78" r={isLit('cortex') ? 3 : 2.2} fill="#34d399" opacity={isLit('cortex') ? 1 : 0.9} />
          <polyline points="148,78 118,52 94,52" fill="none" stroke="#34d399" strokeOpacity={isLit('cortex') ? 1 : 0.65} strokeWidth={isLit('cortex') ? 1.3 : 0.9} strokeLinecap="round" strokeLinejoin="round" />
          <text x="90" y="49" textAnchor="end" className="fill-slate-100 text-[11px] font-semibold">Neocortex</text>
          <text x="90" y="62" textAnchor="end" className="fill-slate-400 text-[9.5px]">Long-Term · {cortexCount}</text>
        </g>

        {/* Region 2: Hippocampus (Inner curved seahorse arch) */}
        <g
          role="button" tabIndex={0} aria-label={`Open Hippocampus Story drawer (${hippocampusCount} entries)`}
          onClick={() => onSelectRegion('hippocampus')}
          onKeyDown={(e) => onKeyActivate(e, () => onSelectRegion('hippocampus'))}
          onMouseEnter={() => setHoveredRegion('hippocampus')}
          onMouseLeave={() => setHoveredRegion(null)}
          className={`cursor-pointer outline-none transition-opacity duration-300 ${regionOpacity('hippocampus')}`}
        >
          <path
            d="M168,158 C176,133 200,122 222,129 C239,135 247,151 241,168 C236,181 223,189 209,188"
            fill="none" stroke="#a78bfa"
            strokeOpacity={isLit('hippocampus') ? 0.72 : hippocampusCount > 0 ? 0.34 : 0.16}
            strokeWidth="17" strokeLinecap="round" filter="url(#brain-soft-glow)"
          />
          <path
            d="M174,162 C174,142 189,129 210,128 C229,127 244,139 245,157 C246,171 236,183 221,186 C212,188 205,185 204,179 C203,173 209,169 216,169 C223,169 228,163 227,155 C226,147 218,142 208,142 C197,142 189,150 187,161 C186,167 180,170 176,167 C174,166 174,164 174,162 Z"
            fill="url(#brain-hippo-grad)" fillOpacity={isLit('hippocampus') ? 0.44 : 0.3}
            stroke={isLit('hippocampus') ? '#22d3ee' : 'url(#brain-hippo-grad)'}
            strokeWidth={isLit('hippocampus') ? 2 : 1.6} strokeLinejoin="round"
            style={isLit('hippocampus') ? { filter: 'drop-shadow(0 0 14px rgba(167,139,250,0.58))' } : undefined}
          />
          <path d="M181,160 C183,144 196,135 212,135 C226,135 237,145 236,159 C235,169 227,177 217,179" fill="none" stroke="#22d3ee" strokeOpacity="0.72" strokeWidth="0.95" strokeLinecap="round" />
          <circle cx="182" cy="166" r={isLit('hippocampus') ? 3 : 2.2} fill="#22d3ee" opacity={isLit('hippocampus') ? 1 : 0.9} />
          <polyline points="182,166 132,232 96,232" fill="none" stroke="#a78bfa" strokeOpacity={isLit('hippocampus') ? 1 : 0.68} strokeWidth={isLit('hippocampus') ? 1.3 : 0.9} strokeLinecap="round" strokeLinejoin="round" />
          <text x="92" y="229" textAnchor="end" className="fill-slate-100 text-[11px] font-semibold">Hippocampus</text>
          <text x="92" y="242" textAnchor="end" className="fill-slate-400 text-[9.5px]">Story · {hippocampusCount}</text>
        </g>
      </svg>
    </div>
  );
}
