import { useState } from 'react';
import { ChevronDown, Globe, ShieldAlert, Sparkles } from 'lucide-react';
import { ipc } from '../../lib/ipc';
import type { GateDecision, PendingGateSnapshot } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';

interface PermissionGateCardProps {
  gate: PendingGateSnapshot;
  onResolve: (gateId: string, decision: GateDecision) => Promise<void>;
}

const REASON_LABELS: Record<string, string> = {
  secure_command: 'Classifier Pause: Novel Terminal Command',
  outside_boundary: 'Classifier Pause: Outside Workspace Boundary',
  safety_floor: 'Hard Safety Floor Gate Triggered',
  protected_git_internal: 'Classifier Pause: Protected .git Internal Write',
  protected_customization: 'Classifier Pause: Protected .crustagent Customization',
  web_fetch: 'Classifier Pause: Outbound Web Request',
};

function parseOption4Input(
  toolName: string,
  raw: string,
): Record<string, unknown> {
  const trimmed = raw.trim();
  const lower = trimmed.toLowerCase();
  for (const pfx of [
    'approve if path is under ',
    'allow if path is under ',
    'approve if path under ',
    'allow if path under ',
    'allow path ',
    'approve path ',
  ]) {
    if (lower.startsWith(pfx)) {
      const pattern = trimmed.slice(pfx.length).trim().replace(/^['"]|['"]$/g, '');
      if (pattern && !pattern.includes('*')) {
        return {
          kind: 'save_condition',
          tool_matcher: toolName,
          condition_kind: 'path_prefix',
          pattern,
          action: 'allow',
          description: `Allow ${toolName} under ${pattern}`,
          session_only: false,
        };
      }
    }
  }
  for (const pfx of ['allow command ', 'approve command ', 'allow ', 'approve ']) {
    if (lower.startsWith(pfx) && toolName === 'run_command') {
      const pattern = trimmed.slice(pfx.length).trim().replace(/^['"]|['"]$/g, '');
      if (pattern && pattern !== '*') {
        return {
          kind: 'save_condition',
          tool_matcher: toolName,
          condition_kind: 'command_prefix',
          pattern,
          action: 'allow',
          description: `Allow command prefix '${pattern}'`,
          session_only: false,
        };
      }
    }
  }
  return { kind: 'deny_with_guidance', guidance: trimmed };
}

export function PermissionGateCard({ gate, onResolve }: PermissionGateCardProps) {
  const [customInput, setCustomInput] = useState('');
  const [whitelistMenuOpen, setWhitelistMenuOpen] = useState(false);
  const [busy, setBusy] = useState(false);

  const submit = async (decision: GateDecision | Record<string, unknown>) => {
    if (busy) return;
    setBusy(true);
    setWhitelistMenuOpen(false);
    try {
      await onResolve(gate.gate_id, decision as GateDecision);
      const kind = (decision as { kind?: string }).kind;
      if (kind === 'always_allow_site' || kind === 'always_deny_site') {
        void useSettingsStore.getState().loadWebRules();
      }
    } finally {
      setBusy(false);
    }
  };

  const isWebGate = gate.spec.reason === 'web_fetch';
  const hasWhitelistRule =
    (gate.spec.allow_prefix_option && !!gate.spec.suggested_prefix) ||
    (gate.spec.allow_site_options && !!gate.spec.suggested_site);

  const handleSaveWhitelist = (sessionOnly: boolean) => {
    if (gate.spec.allow_prefix_option && gate.spec.suggested_prefix) {
      if (sessionOnly) {
        void submit({
          kind: 'save_condition',
          tool_matcher: gate.spec.tool_name,
          condition_kind: 'command_prefix',
          pattern: gate.spec.suggested_prefix,
          action: 'allow',
          description: `Session allow '${gate.spec.suggested_prefix}'`,
          session_only: true,
        });
      } else {
        void submit({ kind: 'always_allow_prefix', prefix: gate.spec.suggested_prefix });
      }
      return;
    }
    if (gate.spec.allow_site_options && gate.spec.suggested_site) {
      if (sessionOnly) {
        void submit({
          kind: 'save_condition',
          tool_matcher: gate.spec.tool_name,
          condition_kind: 'web_host',
          pattern: gate.spec.suggested_site,
          action: 'allow',
          description: `Session allow '${gate.spec.suggested_site}'`,
          session_only: true,
        });
      } else {
        void submit({ kind: 'always_allow_site', pattern: gate.spec.suggested_site });
      }
    }
  };

  const handleApplyOption4 = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!customInput.trim()) return;
    try {
      const res = await ipc.resolveOption4(
        gate.spec.tool_name,
        gate.spec.target_display,
        customInput,
      );
      if (res.kind === 'save_condition') {
        await submit({
          kind: 'save_condition',
          tool_matcher: res.tool_matcher,
          condition_kind: res.condition_kind,
          pattern: res.pattern,
          action: res.action,
          description: res.description,
          session_only: false,
        });
      } else {
        await submit({ kind: 'deny_with_guidance', guidance: res.guidance });
      }
    } catch {
      await submit(parseOption4Input(gate.spec.tool_name, customInput));
    }
  };

  return (
    <div className="rounded-xl border border-amber-500/50 bg-[#1a1610] p-4 shadow-lg">
      <div className="flex items-center gap-2 text-xs font-semibold text-amber-300">
        {isWebGate ? (
          <Globe className="h-4 w-4 shrink-0" />
        ) : (
          <ShieldAlert className="h-4 w-4 shrink-0" />
        )}
        <span>{REASON_LABELS[gate.spec.reason] ?? 'Permission Required'}</span>
      </div>

      <p className="mt-1 text-xs text-slate-300">{gate.spec.reason_detail}</p>

      <div className="mt-3 overflow-x-auto rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-2 font-mono text-xs text-slate-100">
        {gate.spec.target_display}
      </div>

      {/* Options 1, 2, 3 */}
      <div className="mt-3 flex flex-wrap items-center gap-2">
        <button
          type="button"
          disabled={busy}
          onClick={() => void submit({ kind: 'allow_once' })}
          className="rounded-lg bg-sky-400 px-3.5 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-sky-300 disabled:opacity-50"
        >
          1. Approve Once
        </button>

        <button
          type="button"
          disabled={busy}
          onClick={() => void submit({ kind: 'deny', reason: null })}
          className="rounded-lg border border-red-500/40 bg-red-500/10 px-3 py-1.5 text-xs font-medium text-red-300 transition hover:bg-red-500/20 disabled:opacity-50"
        >
          2. Deny
        </button>

        {hasWhitelistRule && (
          <div className="relative">
            <button
              type="button"
              disabled={busy}
              onClick={() => setWhitelistMenuOpen((o) => !o)}
              className="inline-flex items-center gap-1.5 rounded-lg border border-slate-500/50 bg-[#161b22] px-3 py-1.5 text-xs font-medium text-slate-100 transition hover:border-sky-400/60 disabled:opacity-50"
            >
              <span>
                3. Save to Whitelist &ldquo;
                {gate.spec.suggested_prefix ?? gate.spec.suggested_site}&rdquo;
              </span>
              <ChevronDown className="h-3.5 w-3.5 text-slate-400" />
            </button>

            {whitelistMenuOpen && (
              <div className="absolute left-0 top-full z-20 mt-1 w-48 rounded-lg border border-[#30363d] bg-[#161b22] p-1 shadow-xl">
                <button
                  type="button"
                  onClick={() => handleSaveWhitelist(true)}
                  className="block w-full rounded-md px-2.5 py-1.5 text-left text-xs text-slate-200 hover:bg-sky-500/15 hover:text-sky-200"
                >
                  This session only
                </button>
                <button
                  type="button"
                  onClick={() => handleSaveWhitelist(false)}
                  className="block w-full rounded-md px-2.5 py-1.5 text-left text-xs text-slate-200 hover:bg-emerald-500/15 hover:text-emerald-200"
                >
                  Permanently
                </button>
              </div>
            )}
          </div>
        )}

        {gate.spec.allow_site_options && gate.spec.suggested_site && (
          <button
            type="button"
            disabled={busy}
            onClick={() =>
              void submit({ kind: 'always_deny_site', pattern: gate.spec.suggested_site! })
            }
            className="rounded-lg border border-red-500/40 bg-red-500/15 px-3 py-1.5 text-xs font-medium text-red-200 transition hover:bg-red-500/25 disabled:opacity-50"
          >
            Always Deny &ldquo;{gate.spec.suggested_site}&rdquo;
          </button>
        )}
      </div>

      {/* Option 4: Always-present "Or something else?" */}
      <form onSubmit={handleApplyOption4} className="mt-3 border-t border-amber-500/20 pt-2.5">
        <label className="mb-1.5 flex items-center gap-1.5 text-[11px] font-medium text-slate-400">
          <Sparkles className="h-3 w-3 text-amber-400" />
          <span>4. Or something else? (conditional rule or steering guidance)</span>
        </label>
        <div className="flex gap-2">
          <input
            type="text"
            value={customInput}
            onChange={(e) => setCustomInput(e.target.value)}
            placeholder='e.g. "approve if path is under /tmp/" or "no, run cargo check instead"'
            className="min-w-0 flex-1 rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs text-slate-200 placeholder:text-slate-500 focus:border-amber-400/60 focus:outline-none"
          />
          <button
            type="submit"
            disabled={busy || !customInput.trim()}
            className="rounded-lg border border-amber-400/40 bg-amber-400/15 px-3 py-1.5 text-xs font-semibold text-amber-200 transition hover:bg-amber-400/25 disabled:opacity-40"
          >
            Apply
          </button>
        </div>
      </form>
    </div>
  );
}
