import { useEffect, useState } from 'react';
import { Globe, Plus, ShieldBan, ShieldCheck, Trash2 } from 'lucide-react';
import { useSettingsStore } from '../../state/useSettingsStore';

export function WebPermissionsSection() {
  const { webRules, error, loadWebRules, addWebRule, deleteWebRule } = useSettingsStore();
  const [allowInput, setAllowInput] = useState('');
  const [denyInput, setDenyInput] = useState('');
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    void loadWebRules();
  }, [loadWebRules]);

  const allowed = webRules.filter((r) => r.action === 'allow');
  const denied = webRules.filter((r) => r.action === 'deny');

  const handleAdd = async (action: 'allow' | 'deny', e: React.FormEvent) => {
    e.preventDefault();
    const raw = (action === 'allow' ? allowInput : denyInput).trim();
    if (!raw || saving) return;
    setSaving(true);
    try {
      const ok = await addWebRule(action, raw);
      if (ok) {
        if (action === 'allow') setAllowInput('');
        else setDenyInput('');
      }
    } finally {
      setSaving(false);
    }
  };

  return (
    <section className="space-y-3 border-t border-[#262c36] pt-5">
      <div>
        <div className="flex items-center gap-1.5">
          <Globe className="h-4 w-4 text-sky-400" />
          <h3 className="text-sm font-semibold text-slate-100">
            Web Fetch &amp; Search Site Permissions
          </h3>
        </div>
        <p className="mt-0.5 text-xs text-slate-400">
          By default, every <code className="font-mono text-slate-300">web_fetch</code> and{' '}
          <code className="font-mono text-slate-300">web_search</code> request prompts for approval.
          Allowed sites auto-run; denied sites are blocked without prompting (deny always wins).
          Strict <code className="font-mono text-slate-300">https://</code> only; private/local
          networks are always blocked.
        </p>
      </div>

      {error && (
        <div className="rounded-lg border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-300">
          {error}
        </div>
      )}

      <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
        {/* Allowed Sites (Whitelist) */}
        <div className="space-y-2 rounded-xl border border-[#262c36] bg-[#0d1117] p-3">
          <div className="flex items-center gap-1.5 text-xs font-semibold text-emerald-300">
            <ShieldCheck className="h-3.5 w-3.5" />
            <span>Allowed Sites ({allowed.length})</span>
          </div>
          <form onSubmit={(e) => void handleAdd('allow', e)} className="flex gap-1.5">
            <input
              type="text"
              value={allowInput}
              onChange={(e) => setAllowInput(e.target.value)}
              placeholder="docs.rs, *.github.com..."
              spellCheck={false}
              className="min-w-0 flex-1 rounded-md border border-[#262c36] bg-[#131820] px-2.5 py-1.5 font-mono text-xs text-slate-100 placeholder:text-slate-500 focus:border-emerald-400/60 focus:outline-none"
            />
            <button
              type="submit"
              disabled={saving || !allowInput.trim()}
              className="inline-flex items-center gap-1 rounded-md bg-emerald-500/20 px-2.5 py-1.5 text-xs font-medium text-emerald-200 transition hover:bg-emerald-500/30 disabled:opacity-40"
            >
              <Plus className="h-3.5 w-3.5" />
              Allow
            </button>
          </form>

          <div className="max-h-40 space-y-1 overflow-y-auto">
            {allowed.length === 0 ? (
              <p className="py-2 text-[11px] text-slate-500">
                No allowed sites yet. Unlisted sites prompt on every request.
              </p>
            ) : (
              allowed.map((r) => (
                <div
                  key={r.id}
                  className="flex items-center justify-between rounded-md border border-emerald-500/20 bg-emerald-500/5 px-2.5 py-1.5"
                >
                  <code className="truncate font-mono text-xs text-emerald-200">{r.pattern}</code>
                  <button
                    type="button"
                    onClick={() => void deleteWebRule(r.id)}
                    className="ml-2 rounded p-1 text-slate-500 hover:bg-red-500/15 hover:text-red-300"
                    title="Remove allowed site"
                  >
                    <Trash2 className="h-3 w-3" />
                  </button>
                </div>
              ))
            )}
          </div>
        </div>

        {/* Denied Sites (Blacklist) */}
        <div className="space-y-2 rounded-xl border border-[#262c36] bg-[#0d1117] p-3">
          <div className="flex items-center gap-1.5 text-xs font-semibold text-red-300">
            <ShieldBan className="h-3.5 w-3.5" />
            <span>Denied Sites ({denied.length})</span>
          </div>
          <form onSubmit={(e) => void handleAdd('deny', e)} className="flex gap-1.5">
            <input
              type="text"
              value={denyInput}
              onChange={(e) => setDenyInput(e.target.value)}
              placeholder="pastebin.com, *.example.com..."
              spellCheck={false}
              className="min-w-0 flex-1 rounded-md border border-[#262c36] bg-[#131820] px-2.5 py-1.5 font-mono text-xs text-slate-100 placeholder:text-slate-500 focus:border-red-400/60 focus:outline-none"
            />
            <button
              type="submit"
              disabled={saving || !denyInput.trim()}
              className="inline-flex items-center gap-1 rounded-md bg-red-500/20 px-2.5 py-1.5 text-xs font-medium text-red-200 transition hover:bg-red-500/30 disabled:opacity-40"
            >
              <Plus className="h-3.5 w-3.5" />
              Deny
            </button>
          </form>

          <div className="max-h-40 space-y-1 overflow-y-auto">
            {denied.length === 0 ? (
              <p className="py-2 text-[11px] text-slate-500">
                No denied sites. Add a host, <code className="font-mono">*.domain.tld</code>, or{' '}
                <code className="font-mono">host/path</code>.
              </p>
            ) : (
              denied.map((r) => (
                <div
                  key={r.id}
                  className="flex items-center justify-between rounded-md border border-red-500/20 bg-red-500/5 px-2.5 py-1.5"
                >
                  <code className="truncate font-mono text-xs text-red-200">{r.pattern}</code>
                  <button
                    type="button"
                    onClick={() => void deleteWebRule(r.id)}
                    className="ml-2 rounded p-1 text-slate-500 hover:bg-red-500/15 hover:text-red-300"
                    title="Remove denied site"
                  >
                    <Trash2 className="h-3 w-3" />
                  </button>
                </div>
              ))
            )}
          </div>
        </div>
      </div>
    </section>
  );
}
