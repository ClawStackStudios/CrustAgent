import { useEffect, useMemo, useState } from 'react';
import { FileText, Terminal } from 'lucide-react';
import { ipc } from '../../lib/ipc';
import type { MessageRecord, ToolRunRecord } from '../../lib/types';
import { useBrainPanelStore } from '../../state/useBrainPanelStore';
import type { LiveToolCard } from '../../state/useChatStreamStore';
import { CollapsibleSection } from './CollapsibleSection';

interface SessionTerminalsAndSkillsProps {
  workspaceId: string | null;
  toolRuns: ToolRunRecord[];
  liveTools: LiveToolCard[];
  messages: MessageRecord[];
}

interface TerminalRow {
  id: string;
  command: string;
  status: string;
}

interface SkillRow {
  name: string;
  path: string;
}

function parseJsonObj(raw: string | null | undefined): Record<string, unknown> | null {
  if (!raw) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    return parsed && typeof parsed === 'object' ? (parsed as Record<string, unknown>) : null;
  } catch {
    return null;
  }
}

const TERMINAL_DOT: Record<string, string> = {
  running: 'bg-amber-400 animate-pulse',
  succeeded: 'bg-emerald-400',
  failed: 'bg-rose-400',
  denied: 'bg-rose-400',
};

export function SessionTerminalsAndSkills({
  workspaceId,
  toolRuns,
  liveTools,
  messages,
}: SessionTerminalsAndSkillsProps) {
  const sectionOpen = useBrainPanelStore((s) => s.sectionOpen);
  const toggleSection = useBrainPanelStore((s) => s.toggleSection);
  const setMode = useBrainPanelStore((s) => s.setMode);
  const [knownSkills, setKnownSkills] = useState<Record<string, string>>({});

  const isOpen = (id: string, defaultVal: boolean) => sectionOpen[id] ?? defaultVal;

  useEffect(() => {
    let cancelled = false;
    void ipc.listCustomizationsOverview(workspaceId).then((ov) => {
      if (cancelled) return;
      const map: Record<string, string> = {};
      for (const sk of ov.skills) {
        map[sk.name.toLowerCase()] = sk.path;
      }
      setKnownSkills(map);
    }).catch(() => { /* non-fatal */ });
    return () => { cancelled = true; };
  }, [workspaceId]);

  const terminalRows = useMemo<TerminalRow[]>(() => {
    const seen = new Set<string>();
    const rows: TerminalRow[] = [];
    for (const t of liveTools) {
      if (t.toolName !== 'run_command' || seen.has(t.toolRunId)) continue;
      seen.add(t.toolRunId);
      const args = parseJsonObj(t.argsPreview);
      const command = typeof args?.command === 'string' ? args.command : t.toolSummary || 'run_command';
      rows.push({ id: t.toolRunId, command, status: t.status });
    }
    for (let i = toolRuns.length - 1; i >= 0; i -= 1) {
      const r = toolRuns[i];
      if (r.tool_name !== 'run_command' || seen.has(r.id)) continue;
      seen.add(r.id);
      const args = parseJsonObj(r.args_json);
      const command = typeof args?.command === 'string' ? args.command : r.tool_summary || 'run_command';
      rows.push({ id: r.id, command, status: r.status });
    }
    return rows;
  }, [toolRuns, liveTools]);

  const skillsUsed = useMemo<SkillRow[]>(() => {
    const byName = new Map<string, string>();
    for (const r of toolRuns) {
      if (r.tool_name !== 'read_skill') continue;
      const args = parseJsonObj(r.args_json);
      const res = parseJsonObj(r.result_json);
      const name = typeof args?.name === 'string' ? args.name.trim() : '';
      if (!name) continue;
      const path =
        (typeof res?.path === 'string' && res.path) ||
        knownSkills[name.toLowerCase()] ||
        '';
      byName.set(name, path);
    }
    for (const msg of messages) {
      if (msg.role !== 'user') continue;
      const trimmed = msg.content.trim();
      if (!trimmed.startsWith('/')) continue;
      const cmd = trimmed.slice(1).split(/\s+/)[0]?.toLowerCase();
      if (cmd && knownSkills[cmd]) {
        if (!byName.has(cmd)) byName.set(cmd, knownSkills[cmd]);
      }
    }
    return Array.from(byName.entries()).map(([name, path]) => ({ name, path }));
  }, [toolRuns, messages, knownSkills]);

  return (
    <>
      <CollapsibleSection
        title="Terminals"
        count={terminalRows.length}
        open={isOpen('terminals', false)}
        onToggle={() => toggleSection('terminals', false)}
      >
        {terminalRows.length === 0 ? (
          <p className="text-[11px] text-slate-500">No terminal commands run in this session.</p>
        ) : (
          <div className="space-y-0.5">
            {terminalRows.slice(0, 6).map((row) => (
              <button
                key={row.id}
                type="button"
                onClick={() => setMode('terminal')}
                title={row.command}
                className="flex w-full items-center gap-2 rounded px-1.5 py-1 text-left transition hover:bg-[#161b22]"
              >
                <Terminal className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                <span className={`h-1.5 w-1.5 shrink-0 rounded-full ${TERMINAL_DOT[row.status] ?? 'bg-slate-500'}`} />
                <span className="min-w-0 truncate font-mono text-[11px] text-slate-200">{row.command}</span>
              </button>
            ))}
          </div>
        )}
      </CollapsibleSection>

      <CollapsibleSection
        title="Skills Used"
        count={skillsUsed.length}
        open={isOpen('skills', skillsUsed.length > 0)}
        onToggle={() => toggleSection('skills', skillsUsed.length > 0)}
      >
        {skillsUsed.length === 0 ? (
          <p className="text-[11px] text-slate-500">No skills invoked in this session.</p>
        ) : (
          <div className="space-y-0.5">
            {skillsUsed.map((sk) => (
              <div
                key={sk.name}
                title={sk.path || sk.name}
                className="flex items-center gap-2 rounded px-1.5 py-1 text-left"
              >
                <FileText className="h-3.5 w-3.5 shrink-0 text-slate-500" />
                <span className="shrink-0 text-[12px] text-slate-200">{sk.name}</span>
                {sk.path && <span className="min-w-0 truncate text-[11px] text-slate-500">{sk.path}</span>}
              </div>
            ))}
          </div>
        )}
      </CollapsibleSection>
    </>
  );
}
