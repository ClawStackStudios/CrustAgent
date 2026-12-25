import { useEffect, useState } from 'react';
import { GitCommitHorizontal } from 'lucide-react';
import type { GitAttributionConfig } from '../../lib/types';
import { useSettingsStore } from '../../state/useSettingsStore';

const DEFAULT_ATTRIBUTION: GitAttributionConfig = {
  enabled: true,
  author_name: 'CrustAgent',
  author_email: '372530285+CrustAgent@users.noreply.github.com',
  include_model: false,
  two_phase_format: true,
};

function sanitizePreview(raw: string): string {
  return raw.replace(/[\r\n<>]/g, '').trim().replace(/\s+/g, ' ');
}

export function GitAttributionSection() {
  const { settings, updateSettings } = useSettingsStore();
  const attr: GitAttributionConfig = {
    ...DEFAULT_ATTRIBUTION,
    ...(settings.git_attribution ?? {}),
  };

  const [nameDraft, setNameDraft] = useState(attr.author_name);
  const [emailDraft, setEmailDraft] = useState(attr.author_email);

  useEffect(() => {
    setNameDraft(attr.author_name);
  }, [attr.author_name]);

  useEffect(() => {
    setEmailDraft(attr.author_email);
  }, [attr.author_email]);

  const commitPatch = (patch: Partial<GitAttributionConfig>) => {
    void updateSettings({
      git_attribution: { ...attr, ...patch },
    });
  };

  const previewName = sanitizePreview(nameDraft) || 'CrustAgent';
  const previewEmail = sanitizePreview(emailDraft) || '372530285+CrustAgent@users.noreply.github.com';
  const previewDisplay = attr.include_model ? `${previewName} (model)` : previewName;

  return (
    <section className="space-y-2">
      <div className="flex items-center gap-1.5">
        <GitCommitHorizontal className="h-3.5 w-3.5 text-emerald-400" />
        <h4 className="text-xs font-semibold text-slate-200">Git Attribution</h4>
      </div>
      <div className="space-y-3 rounded-xl border border-[#262c36] bg-[#0d1117] p-4">
        <div className="flex items-center justify-between gap-4">
          <div>
            <div className="text-xs font-medium text-slate-200">Attribute Git Commits</div>
            <div className="mt-0.5 text-[11px] text-slate-400">
              Adds a <code className="font-mono">Co-Authored-By:</code> trailer on agent commits.
              No GitHub or Gitea login required.
            </div>
          </div>
          <label className="relative inline-flex cursor-pointer items-center">
            <input
              type="checkbox"
              checked={attr.enabled}
              onChange={(e) => commitPatch({ enabled: e.target.checked })}
              className="peer sr-only"
              aria-label="Attribute Git Commits"
            />
            <div className="h-5 w-9 rounded-full bg-[#303846] transition peer-checked:bg-emerald-500 after:absolute after:left-0.5 after:top-0.5 after:h-4 after:w-4 after:rounded-full after:bg-white after:transition peer-checked:after:translate-x-4" />
          </label>
        </div>

        <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
          <label className="block space-y-1">
            <span className="text-[11px] font-medium text-slate-300">Co-author Name</span>
            <input
              type="text"
              disabled={!attr.enabled}
              value={nameDraft}
              onChange={(e) => setNameDraft(e.target.value)}
              onBlur={() => commitPatch({ author_name: sanitizePreview(nameDraft) || 'CrustAgent' })}
              className="w-full rounded-lg border border-[#303846] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-200 disabled:opacity-40"
            />
          </label>
          <label className="block space-y-1">
            <span className="text-[11px] font-medium text-slate-300">Co-author Email</span>
            <input
              type="text"
              disabled={!attr.enabled}
              value={emailDraft}
              onChange={(e) => setEmailDraft(e.target.value)}
              onBlur={() =>
                commitPatch({
                  author_email: sanitizePreview(emailDraft) || '372530285+CrustAgent@users.noreply.github.com',
                })
              }
              placeholder="372530285+CrustAgent@users.noreply.github.com"
              className="w-full rounded-lg border border-[#303846] bg-[#161b22] px-2.5 py-1.5 text-xs text-slate-200 disabled:opacity-40"
            />
          </label>
        </div>

        <div className="flex flex-col gap-2 pt-0.5 sm:flex-row sm:items-center sm:gap-5">
          <label className="flex items-center gap-2 text-[11px] text-slate-300">
            <input
              type="checkbox"
              disabled={!attr.enabled}
              checked={attr.two_phase_format}
              onChange={(e) => commitPatch({ two_phase_format: e.target.checked })}
              className="rounded border-[#303846] bg-[#161b22] disabled:opacity-40"
            />
            2-phase attribution (User-Intention + Execution)
          </label>
          <label className="flex items-center gap-2 text-[11px] text-slate-300">
            <input
              type="checkbox"
              disabled={!attr.enabled}
              checked={attr.include_model}
              onChange={(e) => commitPatch({ include_model: e.target.checked })}
              className="rounded border-[#303846] bg-[#161b22] disabled:opacity-40"
            />
            Include active model name
          </label>
        </div>

        <div className="rounded-lg border border-[#262c36] bg-[#161b22] px-3 py-2 font-mono text-[11px] text-slate-300">
          {attr.enabled ? (
            <>
              {attr.two_phase_format && (
                <div className="text-slate-400">User-Intention: &lt;session intent&gt;</div>
              )}
              <div>
                Co-Authored-By: {previewDisplay} &lt;{previewEmail}&gt;
              </div>
            </>
          ) : (
            <span className="text-slate-500">Disabled — agent commits use only your git author.</span>
          )}
        </div>
      </div>
    </section>
  );
}
