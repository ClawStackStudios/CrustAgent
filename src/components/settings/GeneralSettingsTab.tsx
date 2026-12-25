import { useState } from 'react';
import { Cpu, Globe, Shield } from 'lucide-react';
import type { ClassifierAutoBehavior, PermissionMode, PlanReviewPolicy } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';
import { GitAttributionSection } from './GitAttributionSection';

export function GeneralSettingsTab() {
  const { settings, models, updateSettings, setActiveTab, webRules } = useSettingsStore();
  const workspaces = useWorkbenchStore((s) => s.workspaces);

  const modifiedProjectsCount = workspaces.filter((w) => w.permission_mode_override != null).length;
  const classifierMode = settings.classifier_mode ?? 'manual';
  const autoBehavior: ClassifierAutoBehavior = settings.classifier_auto_behavior ?? 'advisory_only';
  const planPolicy: PlanReviewPolicy = settings.plan_review_policy ?? 'always_ask';
  const [policyDraft, setPolicyDraft] = useState(settings.classifier_policy_prompt ?? '');

  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-base font-semibold text-slate-100">General</h3>
        <p className="mt-0.5 text-xs text-slate-400">
          Configure global permission presets, Active Auto Classifier, and agent behavior.
        </p>
      </div>

      {/* Global Permissions */}
      <section className="space-y-2">
        <h4 className="text-xs font-semibold text-slate-200">Global Permissions</h4>
        <div className="divide-y divide-[#262c36] rounded-xl border border-[#262c36] bg-[#0d1117]">
          <div className="flex items-center justify-between gap-4 px-4 py-3">
            <div>
              <div className="text-xs font-medium text-slate-200">Permission Preset</div>
              <div className="mt-0.5 text-[11px] text-slate-400">
                Controls the actions the agent can take.
                {modifiedProjectsCount > 0 && (
                  <span className="ml-1 text-slate-300">
                    Modified in {modifiedProjectsCount} project{modifiedProjectsCount === 1 ? '' : 's'}
                  </span>
                )}
              </div>
            </div>
            <select
              value={settings.global_permission_mode}
              onChange={(e) =>
                void updateSettings({ global_permission_mode: e.target.value as PermissionMode })
              }
              className="rounded-lg border border-[#303846] bg-[#161b22] px-3 py-1.5 text-xs text-slate-100 focus:border-sky-400 focus:outline-none"
            >
              <option value="request_review">Request Review</option>
              <option value="secure">Default</option>
              <option value="turbo">Turbo</option>
            </select>
          </div>

          <div className="flex items-center justify-between gap-4 px-4 py-3">
            <div className="flex items-center gap-2.5">
              <Shield className="h-4 w-4 text-slate-400" />
              <div>
                <div className="text-xs font-medium text-slate-200">Tool Permissions</div>
                <div className="text-[11px] text-slate-400">
                  Modify saved prefix rules and conditional classifier allow/deny rules.
                </div>
              </div>
            </div>
            <button
              type="button"
              onClick={() => setActiveTab('permissions')}
              className="rounded-lg border border-[#303846] bg-[#161b22] px-3 py-1 text-xs font-medium text-slate-200 hover:bg-[#212835]"
            >
              Open
            </button>
          </div>

          <div className="flex items-center justify-between gap-4 px-4 py-3">
            <div className="flex items-center gap-2.5">
              <Globe className="h-4 w-4 text-slate-400" />
              <div>
                <div className="text-xs font-medium text-slate-200">
                  Network Access Rules <span className="ml-1 text-slate-500">({webRules.length})</span>
                </div>
                <div className="text-[11px] text-slate-400">
                  Configure allowed and denied URLs for reading.
                </div>
              </div>
            </div>
            <button
              type="button"
              onClick={() => setActiveTab('permissions')}
              className="rounded-lg border border-[#303846] bg-[#161b22] px-3 py-1 text-xs font-medium text-slate-200 hover:bg-[#212835]"
            >
              Open
            </button>
          </div>
        </div>
      </section>

      {/* Classifier Agent (Auto Mode) */}
      <section className="space-y-2">
        <div className="flex items-center gap-1.5">
          <Cpu className="h-3.5 w-3.5 text-sky-400" />
          <h4 className="text-xs font-semibold text-slate-200">Classifier Agent (Auto Mode)</h4>
        </div>
        <div className="space-y-3 rounded-xl border border-[#262c36] bg-[#0d1117] p-4">
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <label className="block space-y-1">
              <span className="text-[11px] font-medium text-slate-300">Classifier Mode</span>
              <select
                value={classifierMode}
                onChange={(e) =>
                  void updateSettings({ classifier_mode: e.target.value as 'manual' | 'auto' })
                }
                className="w-full rounded-lg border border-[#303846] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-200"
              >
                <option value="manual">Manual ($0 deterministic rules)</option>
                <option value="auto">Auto (Classifier Model)</option>
              </select>
            </label>

            <label className="block space-y-1">
              <span className="text-[11px] font-medium text-slate-300">Auto Behavior</span>
              <select
                value={autoBehavior}
                disabled={classifierMode !== 'auto'}
                onChange={(e) =>
                  void updateSettings({
                    classifier_auto_behavior: e.target.value as ClassifierAutoBehavior,
                  })
                }
                className="w-full rounded-lg border border-[#303846] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-200 disabled:opacity-40"
              >
                <option value="advisory_only">Advisory Only (Risk summaries on gate)</option>
                <option value="active_guard">Active Guard (Claude-style watcher)</option>
              </select>
            </label>
          </div>

          <label className="block space-y-1">
            <span className="text-[11px] font-medium text-slate-300">Classifier Model</span>
            <select
              value={settings.classifier_model_id ?? ''}
              disabled={classifierMode !== 'auto'}
              onChange={(e) =>
                void updateSettings({ classifier_model_id: e.target.value || null })
              }
              className="w-full rounded-lg border border-[#303846] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-200 disabled:opacity-40"
            >
              <option value="">Deterministic fallback only (unset)</option>
              {models.map((m) => (
                <option key={m.id} value={m.id}>
                  {m.name} ({m.id})
                </option>
              ))}
            </select>
          </label>

          <label className="block space-y-1">
            <span className="text-[11px] font-medium text-slate-300">
              Custom Classifier Policy (optional)
            </span>
            <textarea
              rows={2}
              disabled={classifierMode !== 'auto'}
              value={policyDraft}
              onChange={(e) => setPolicyDraft(e.target.value)}
              onBlur={() =>
                void updateSettings({ classifier_policy_prompt: policyDraft.trim() || null })
              }
              placeholder="e.g. Allow local cargo/npm test runs; always gate network curl, package installs, or git push."
              className="w-full rounded-lg border border-[#303846] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-200 placeholder:text-slate-500 disabled:opacity-40"
            />
          </label>
        </div>
      </section>

      {/* Agent Behavior */}
      <section className="space-y-2">
        <h4 className="text-xs font-semibold text-slate-200">Agent Behavior</h4>
        <div className="flex items-center justify-between gap-4 rounded-xl border border-[#262c36] bg-[#0d1117] px-4 py-3">
          <div>
            <div className="text-xs font-medium text-slate-200">Plan Review Policy</div>
            <div className="mt-0.5 text-[11px] text-slate-400">
              Whether the agent asks you to review its plan before proceeding. Type <code className="font-mono">/plan</code>.
            </div>
          </div>
          <select
            value={planPolicy}
            onChange={(e) =>
              void updateSettings({ plan_review_policy: e.target.value as PlanReviewPolicy })
            }
            className="rounded-lg border border-[#303846] bg-[#161b22] px-3 py-1.5 text-xs text-slate-100"
          >
            <option value="always_ask">Always Ask</option>
            <option value="auto_proceed">Auto Proceed</option>
          </select>
        </div>
      </section>

      <GitAttributionSection />
    </div>
  );
}
