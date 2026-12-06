import { useState } from 'react';
import { Lock, Plus, Sparkles, Trash2 } from 'lucide-react';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import type { NudgeCadenceType } from '../../lib/types';
import { StatusPill } from '../shared/StatusPill';

export function NudgesTab() {
  const { nudges, saveCustomNudge, deleteCustomNudge } = useSettingsStore();
  const activeWorkspaceId = useWorkbenchStore((s) => s.activeWorkspaceId);

  const [name, setName] = useState('');
  const [prompt, setPrompt] = useState('');
  const [cadenceType, setCadenceType] = useState<NudgeCadenceType>('turns');
  const [cadenceValue, setCadenceValue] = useState(5);
  const [scopeToProject, setScopeToProject] = useState(false);

  const handleAdd = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !prompt.trim()) return;
    await saveCustomNudge({
      workspace_id: scopeToProject ? activeWorkspaceId : null,
      name: name.trim(),
      prompt: prompt.trim(),
      cadence_type: cadenceType,
      cadence_value: Math.max(1, cadenceValue),
      enabled: true,
    });
    setName('');
    setPrompt('');
  };

  return (
    <div className="space-y-6">
      {/* Built-in Non-Configurable Invariants */}
      <section className="space-y-2.5">
        <div className="flex items-center gap-2">
          <Lock className="h-3.5 w-3.5 text-violet-400" />
          <h3 className="text-sm font-semibold text-slate-100">Built-in Harness Invariants</h3>
        </div>
        <div className="space-y-2">
          {nudges.builtin.map((b) => (
            <div
              key={b.key}
              className="rounded-lg border border-[#262c36] bg-[#0d1117] px-3.5 py-2.5"
            >
              <div className="flex items-center justify-between gap-2">
                <span className="text-xs font-semibold text-slate-200">{b.name}</span>
                <StatusPill tone="violet">{b.cadence_description}</StatusPill>
              </div>
              <p className="mt-1 text-[11px] text-slate-400">{b.description}</p>
            </div>
          ))}
        </div>
      </section>

      {/* Custom User Nudges */}
      <section className="space-y-3">
        <div className="flex items-center gap-2">
          <Sparkles className="h-3.5 w-3.5 text-sky-400" />
          <h3 className="text-sm font-semibold text-slate-100">Custom Ephemeral Nudges</h3>
        </div>

        <form
          onSubmit={(e) => void handleAdd(e)}
          className="space-y-2.5 rounded-xl border border-[#262c36] bg-[#0d1117] p-3.5"
        >
          <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
            <input
              type="text"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="Nudge name (e.g. Check Tests)"
              className="rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
            />
            <select
              value={cadenceType}
              onChange={(e) => setCadenceType(e.target.value as NudgeCadenceType)}
              className="rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-200 focus:border-sky-400 focus:outline-none"
            >
              <option value="turns">Every N turns</option>
              <option value="tool_calls">Every N tool calls</option>
            </select>
            <input
              type="number"
              min={1}
              max={100}
              value={cadenceValue}
              onChange={(e) => setCadenceValue(Number(e.target.value))}
              className="rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1.5 font-mono text-xs text-slate-100 focus:border-sky-400 focus:outline-none"
            />
          </div>
          <textarea
            rows={2}
            value={prompt}
            onChange={(e) => setPrompt(e.target.value)}
            placeholder="Ephemeral reminder injected into context when cadence hits..."
            className="w-full rounded-lg border border-[#262c36] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-100 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
          />
          <div className="flex items-center justify-between">
            <label className="flex items-center gap-2 text-[11px] text-slate-400">
              <input
                type="checkbox"
                checked={scopeToProject}
                disabled={!activeWorkspaceId}
                onChange={(e) => setScopeToProject(e.target.checked)}
                className="accent-sky-400"
              />
              Scope to active workspace only
            </label>
            <button
              type="submit"
              disabled={!name.trim() || !prompt.trim()}
              className="inline-flex items-center gap-1 rounded-lg bg-sky-500 px-3 py-1.5 text-xs font-semibold text-slate-950 hover:bg-sky-400 disabled:opacity-40"
            >
              <Plus className="h-3.5 w-3.5" />
              Add Nudge
            </button>
          </div>
        </form>

        <div className="space-y-2">
          {nudges.custom.map((n) => (
            <div
              key={n.id}
              className="flex items-start justify-between gap-3 rounded-lg border border-[#262c36] bg-[#0d1117] px-3.5 py-2.5"
            >
              <div className="min-w-0">
                <div className="flex items-center gap-2">
                  <input
                    type="checkbox"
                    checked={n.enabled}
                    onChange={() =>
                      void saveCustomNudge({
                        id: n.id,
                        workspace_id: n.workspace_id,
                        name: n.name,
                        prompt: n.prompt,
                        cadence_type: n.cadence_type,
                        cadence_value: n.cadence_value,
                        enabled: !n.enabled,
                      })
                    }
                    className="accent-sky-400"
                  />
                  <span className="text-xs font-semibold text-slate-200">{n.name}</span>
                  <StatusPill tone="cyan">
                    every {n.cadence_value} {n.cadence_type === 'turns' ? 'turns' : 'tools'}
                  </StatusPill>
                  {n.workspace_id && <StatusPill tone="slate">Project</StatusPill>}
                </div>
                <p className="mt-1 text-[11px] text-slate-400">{n.prompt}</p>
              </div>
              <button
                type="button"
                onClick={() => void deleteCustomNudge(n.id, activeWorkspaceId)}
                className="rounded p-1 text-slate-500 hover:bg-red-500/15 hover:text-red-300"
                title="Delete nudge"
              >
                <Trash2 className="h-3.5 w-3.5" />
              </button>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}
