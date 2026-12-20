import { useEffect, useRef, useState } from 'react';
import { ChevronDown, Globe, ShieldAlert, Sparkles } from 'lucide-react';
import { ipc } from '../../lib/ipc';
import type { GateDecision, PendingGateSnapshot } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';

interface PermissionGateCardProps {
  gate: PendingGateSnapshot;
  onResolve: (gateId: string, decision: GateDecision) => Promise<void>;
}

import { parseOption4Input, REASON_LABELS } from './permissionGateHelpers';

export function PermissionGateCard({ gate, onResolve }: PermissionGateCardProps) {
  const [customInput, setCustomInput] = useState('');
  const [whitelistMenuOpen, setWhitelistMenuOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const option4InputRef = useRef<HTMLInputElement | null>(null);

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

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (busy || e.metaKey || e.ctrlKey || e.altKey) return;
      const target = e.target as HTMLElement | null;
      if (
        target &&
        (target.tagName === 'INPUT' ||
          target.tagName === 'TEXTAREA' ||
          target.tagName === 'SELECT' ||
          target.isContentEditable)
      ) {
        if (e.key === 'Escape' && target === option4InputRef.current) {
          target.blur();
        }
        return;
      }

      if (e.key === 'Escape' && whitelistMenuOpen) {
        e.preventDefault();
        setWhitelistMenuOpen(false);
        return;
      }
      if (whitelistMenuOpen) {
        if (e.key === '1') {
          e.preventDefault();
          handleSaveWhitelist(true);
        } else if (e.key === '2') {
          e.preventDefault();
          handleSaveWhitelist(false);
        }
        return;
      }

      if (e.key === '1') {
        e.preventDefault();
        void submit({ kind: 'allow_once' });
      } else if (e.key === '2') {
        e.preventDefault();
        void submit({ kind: 'deny', reason: null });
      } else if (e.key === '3' && hasWhitelistRule) {
        e.preventDefault();
        setWhitelistMenuOpen(true);
      } else if (e.key === '4') {
        e.preventDefault();
        option4InputRef.current?.focus();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  });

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
                  1. This session only
                </button>
                <button
                  type="button"
                  onClick={() => handleSaveWhitelist(false)}
                  className="block w-full rounded-md px-2.5 py-1.5 text-left text-xs text-slate-200 hover:bg-emerald-500/15 hover:text-emerald-200"
                >
                  2. Permanently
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
            ref={option4InputRef}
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
