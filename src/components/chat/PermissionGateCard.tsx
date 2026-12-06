import { useState } from 'react';
import { Globe, ShieldAlert } from 'lucide-react';
import type { GateDecision, PendingGateSnapshot } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';

interface PermissionGateCardProps {
  gate: PendingGateSnapshot;
  onResolve: (gateId: string, decision: GateDecision) => Promise<void>;
}

const REASON_LABELS: Record<string, string> = {
  secure_command: 'Permission Required: Run Terminal Command',
  outside_boundary: 'Permission Required: Outside Workspace Boundary',
  safety_floor: 'Hard Safety Floor Gate Triggered',
  protected_git_internal: 'Permission Required: Protected .git Internal Write',
  web_fetch: 'Permission Required: Outbound Web Request',
};

export function PermissionGateCard({ gate, onResolve }: PermissionGateCardProps) {
  const [denyReason, setDenyReason] = useState('');
  const [busy, setBusy] = useState(false);

  const submit = async (decision: GateDecision) => {
    if (busy) return;
    setBusy(true);
    try {
      await onResolve(gate.gate_id, decision);
      if (decision.kind === 'always_allow_site' || decision.kind === 'always_deny_site') {
        void useSettingsStore.getState().loadWebRules();
      }
    } finally {
      setBusy(false);
    }
  };

  const isWebGate = gate.spec.reason === 'web_fetch';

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

      <div className="mt-3 flex flex-wrap items-center gap-2">
        <button
          type="button"
          disabled={busy}
          onClick={() => void submit({ kind: 'allow_once' })}
          className="rounded-lg bg-sky-400 px-3.5 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-sky-300 disabled:opacity-50"
        >
          Allow Once
        </button>

        {gate.spec.allow_prefix_option && gate.spec.suggested_prefix && (
          <button
            type="button"
            disabled={busy}
            onClick={() =>
              void submit({
                kind: 'always_allow_prefix',
                prefix: gate.spec.suggested_prefix!,
              })
            }
            className="rounded-lg border border-slate-500/50 bg-[#161b22] px-3 py-1.5 text-xs font-medium text-slate-100 transition hover:border-sky-400/60 disabled:opacity-50"
          >
            Always Allow &ldquo;{gate.spec.suggested_prefix}&rdquo;
          </button>
        )}

        {gate.spec.allow_site_options && gate.spec.suggested_site && (
          <>
            <button
              type="button"
              disabled={busy}
              onClick={() =>
                void submit({
                  kind: 'always_allow_site',
                  pattern: gate.spec.suggested_site!,
                })
              }
              className="rounded-lg border border-emerald-500/40 bg-emerald-500/10 px-3 py-1.5 text-xs font-medium text-emerald-200 transition hover:bg-emerald-500/20 disabled:opacity-50"
            >
              Always Allow &ldquo;{gate.spec.suggested_site}&rdquo;
            </button>
            <button
              type="button"
              disabled={busy}
              onClick={() =>
                void submit({
                  kind: 'always_deny_site',
                  pattern: gate.spec.suggested_site!,
                })
              }
              className="rounded-lg border border-red-500/40 bg-red-500/15 px-3 py-1.5 text-xs font-medium text-red-200 transition hover:bg-red-500/25 disabled:opacity-50"
            >
              Always Deny &ldquo;{gate.spec.suggested_site}&rdquo;
            </button>
          </>
        )}

        <button
          type="button"
          disabled={busy}
          onClick={() =>
            void submit({
              kind: 'deny',
              reason: denyReason.trim() || null,
            })
          }
          className="rounded-lg border border-red-500/40 bg-red-500/10 px-3 py-1.5 text-xs font-medium text-red-300 transition hover:bg-red-500/20 disabled:opacity-50"
        >
          Deny
        </button>

        <input
          type="text"
          value={denyReason}
          onChange={(e) => setDenyReason(e.target.value)}
          placeholder="Optional denial reason..."
          className="min-w-[160px] flex-1 rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs text-slate-200 placeholder:text-slate-500 focus:border-amber-400/60 focus:outline-none"
        />
      </div>
    </div>
  );
}
