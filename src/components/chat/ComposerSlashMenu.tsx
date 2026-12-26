export type SlashCategory = 'builtin' | 'workflow' | 'skill' | 'plugin';

export interface SlashCommandItem {
  name: string;
  category: SlashCategory;
  description: string;
  argument_hint?: string | null;
  scope?: string;
}

export interface RawSlashItem {
  name: string;
  tier?: string;
  category?: string;
  kind?: string;
  description?: string;
  argument_hint?: string | null;
  scope?: string;
}

export const SLASH_GROUPS: { key: SlashCategory; label: string; badge: string }[] = [
  { key: 'builtin', label: 'Built-in', badge: 'text-amber-300 bg-amber-500/10 border-amber-400/30' },
  { key: 'workflow', label: 'Workflow', badge: 'text-teal-300 bg-teal-500/10 border-teal-400/30' },
  { key: 'skill', label: 'Skill', badge: 'text-sky-300 bg-sky-500/10 border-sky-400/30' },
  { key: 'plugin', label: 'Plugin', badge: 'text-purple-300 bg-purple-500/10 border-purple-400/30' },
];

export const BUILTIN_COMMANDS: SlashCommandItem[] = [
  { name: 'goal', category: 'builtin', argument_hint: '<objective>', description: 'Run autonomous goal loop until verified complete' },
  { name: 'cancel-goal', category: 'builtin', description: 'Cancel the active /goal in this conversation' },
  { name: 'plan', category: 'builtin', argument_hint: '[objective]', description: 'Enter read-only planning mode until plan is approved' },
  { name: 'session-open', category: 'builtin', argument_hint: '[intent]', description: 'Lock session for context reconstruction before editing' },
  { name: 'compact', category: 'builtin', argument_hint: '[focus-note]', description: 'Run Story Flush and compact older turns' },
  { name: 'dream', category: 'builtin', description: 'Run cross-conversation Dreamer to surface habits and cleanup proposals' },
  { name: 'distill', category: 'builtin', argument_hint: '[skill|plugin] [session|corpus]', description: 'Reverse-engineer session or corpus into a skill or plugin' },
];

export function normalizeSlashCategory(raw: RawSlashItem): SlashCategory {
  const c = (raw.tier ?? raw.category ?? raw.kind ?? '').toLowerCase();
  if (c === 'builtin' || c === 'built-in' || c === 'built_in') return 'builtin';
  if (c === 'workflow') return 'workflow';
  if (c === 'plugin' || raw.scope?.includes('plugin') || raw.name.includes(':')) return 'plugin';
  return 'skill';
}

interface ComposerSlashMenuProps {
  groupedMatches: Array<{ key: SlashCategory; label: string; badge: string; items: SlashCommandItem[] }>;
  activeName?: string;
  onSelect: (name: string) => void;
}

export function ComposerSlashMenu({ groupedMatches, activeName, onSelect }: ComposerSlashMenuProps) {
  return (
    <div className="mb-2 max-h-60 overflow-y-auto rounded-2xl border border-[#262c36] bg-[#0d1117] p-1.5 shadow-lg">
      {groupedMatches.map((grp) => (
        <div key={grp.key} className="mb-1.5 last:mb-0">
          <div className="px-2 py-0.5 font-mono text-[10px] font-semibold uppercase tracking-wider text-slate-500">
            {grp.label}
          </div>
          {grp.items.map((item) => (
            <button
              key={`${grp.key}:${item.name}`}
              type="button"
              onClick={() => onSelect(item.name)}
              className={`flex w-full items-center justify-between gap-2 rounded-xl px-2.5 py-1.5 text-left text-xs transition ${
                activeName === item.name ? 'bg-[#191f2a]' : 'hover:bg-[#191f2a]'
              }`}
            >
              <div className="min-w-0">
                <span className="font-mono font-semibold text-sky-300">/{item.name}</span>
                {item.argument_hint && (
                  <span className="ml-1.5 font-mono text-[10px] text-slate-500">{item.argument_hint}</span>
                )}
                <p className="truncate text-[11px] text-slate-400">{item.description}</p>
              </div>
              <span className={`shrink-0 rounded-full border px-2 py-0.5 font-mono text-[9px] ${grp.badge}`}>
                {item.scope ?? grp.label}
              </span>
            </button>
          ))}
        </div>
      ))}
    </div>
  );
}
