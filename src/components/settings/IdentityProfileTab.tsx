import { useEffect, useState } from 'react';
import { Check, Copy, Save, Sparkles, Trash2, User } from 'lucide-react';
import { formatIpcError, ipc, type GlobalCoreFileStatus } from '../../lib/ipc';

const FILE_META: Record<string, { label: string; hint: string }> = {
  'IDENTITY.md': {
    label: 'Identity',
    hint: 'Who the agent is — name, role, vibe, and mark. Global across all projects.',
  },
  'SOUL.md': {
    label: 'Soul',
    hint: 'Relationship dynamic, tone, pushback vs. execution, and automation comfort.',
  },
  'USER.md': {
    label: 'User',
    hint: 'Fixed 4,000-char profile: who you are, coding style, stack, and redlines.',
  },
  'TOOLS.md': {
    label: 'Tools',
    hint: 'Environment by consent — which local tools you want the agent to use.',
  },
};

export function IdentityProfileTab() {
  const [files, setFiles] = useState<GlobalCoreFileStatus[]>([]);
  const [activeFile, setActiveFile] = useState<string>('USER.md');
  const [draft, setDraft] = useState('');
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [status, setStatus] = useState<{ kind: 'ok' | 'err'; text: string } | null>(null);
  const [copiedCmd, setCopiedCmd] = useState(false);

  const loadFiles = async (keepSelection = true) => {
    try {
      setLoading(true);
      const list = await ipc.readGlobalCoreFiles();
      setFiles(list);
      const target = list.find((f) => f.filename === activeFile) ?? list[0];
      if (target && (keepSelection || !activeFile)) {
        setActiveFile(target.filename);
        setDraft(target.content);
      }
      setStatus(null);
    } catch (e) {
      setStatus({ kind: 'err', text: formatIpcError(e) });
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void loadFiles();
  }, []);

  const current = files.find((f) => f.filename === activeFile) ?? null;
  const meta = current ? FILE_META[current.filename] : null;
  const draftChars = draft.trim().length;
  const maxChars = current?.max_chars ?? 4000;
  const pct = Math.min(100, Math.round((draftChars / maxChars) * 100));
  const overCap = draftChars > maxChars;
  const nearCap = !overCap && draftChars >= maxChars * 0.85;
  const dirty = current ? draft !== current.content : false;

  const selectTab = (f: GlobalCoreFileStatus) => {
    setActiveFile(f.filename);
    setDraft(f.content);
    setStatus(null);
  };

  const handleSave = async () => {
    if (!current || overCap) return;
    setSaving(true);
    try {
      const updated = await ipc.saveGlobalCoreFile(current.filename, draft);
      setFiles(updated);
      const fresh = updated.find((f) => f.filename === current.filename);
      if (fresh) setDraft(fresh.content);
      setStatus({ kind: 'ok', text: `Saved ${current.filename} to ~/.crustagent/` });
    } catch (e) {
      setStatus({ kind: 'err', text: formatIpcError(e) });
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async () => {
    if (!current || !current.exists) return;
    setSaving(true);
    try {
      const updated = await ipc.deleteGlobalCoreFile(current.filename);
      setFiles(updated);
      setDraft('');
      setStatus({ kind: 'ok', text: `Removed ${current.filename} from ~/.crustagent/` });
    } catch (e) {
      setStatus({ kind: 'err', text: formatIpcError(e) });
    } finally {
      setSaving(false);
    }
  };

  const copyInterview = () => {
    void navigator.clipboard?.writeText('/interview');
    setCopiedCmd(true);
    setTimeout(() => setCopiedCmd(false), 1800);
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h3 className="flex items-center gap-2 text-sm font-semibold text-slate-100">
            <User className="h-4 w-4 text-sky-400" />
            Identity &amp; Profile (Global)
          </h3>
          <p className="mt-0.5 text-xs text-slate-400">
            Optional global files in <code className="font-mono text-slate-300">~/.crustagent/</code> alongside <code className="font-mono text-slate-300">CRUSTAGENT.md</code>. Never auto-created on boot; any present file is read passively.
          </p>
        </div>
        <button
          type="button"
          onClick={copyInterview}
          className="inline-flex items-center gap-1.5 rounded-full border border-sky-500/40 bg-sky-500/10 px-3 py-1.5 text-[11px] font-medium text-sky-200 transition hover:bg-sky-500/20"
          title="Copy /interview command to run in chat"
        >
          {copiedCmd ? <Check className="h-3.5 w-3.5 text-emerald-400" /> : <Sparkles className="h-3.5 w-3.5" />}
          {copiedCmd ? 'Copied /interview' : 'Copy /interview'}
        </button>
      </div>

      <div className="flex flex-wrap gap-1.5">
        {files.map((f) => {
          const active = f.filename === activeFile;
          return (
            <button
              key={f.filename}
              type="button"
              onClick={() => selectTab(f)}
              className={`inline-flex items-center gap-1.5 rounded-full border px-3 py-1 text-[11px] font-medium transition ${
                active
                  ? 'border-sky-400/60 bg-sky-500/15 text-slate-100'
                  : 'border-[#262c36] bg-[#131820] text-slate-400 hover:border-slate-500 hover:text-slate-200'
              }`}
            >
              <span className={`h-1.5 w-1.5 rounded-full ${f.exists ? 'bg-emerald-400' : 'bg-slate-600'}`} />
              <span className="font-mono">{f.filename}</span>
            </button>
          );
        })}
      </div>

      {loading && (
        <div className="rounded-2xl border border-[#262c36] bg-[#131820] p-6 text-center text-xs text-slate-400">
          Loading global core files...
        </div>
      )}

      {!loading && current && (
        <div className="space-y-3 rounded-2xl border border-[#262c36] bg-[#131820] p-4">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <div className="flex items-center gap-2 text-xs font-semibold text-slate-100">
                <span>{meta?.label ?? current.filename}</span>
                <span className={`rounded-full px-2 py-0.5 text-[10px] font-medium ${current.exists ? 'bg-emerald-500/15 text-emerald-300' : 'bg-slate-700/50 text-slate-400'}`}>
                  {current.exists ? 'Active' : 'Not created'}
                </span>
              </div>
              <p className="mt-0.5 text-[11px] text-slate-400">{meta?.hint}</p>
            </div>
            <div className="w-40 space-y-1">
              <div className="flex justify-between font-mono text-[10px] text-slate-400">
                <span>{draftChars.toLocaleString()} / {maxChars.toLocaleString()}</span>
                <span className={overCap ? 'text-rose-400' : nearCap ? 'text-amber-300' : 'text-emerald-400'}>
                  {pct}%
                </span>
              </div>
              <div className="h-1.5 w-full overflow-hidden rounded-full bg-[#262c36]">
                <div
                  className={`h-full transition-all ${overCap ? 'bg-rose-400' : nearCap ? 'bg-amber-400' : 'bg-emerald-400'}`}
                  style={{ width: `${pct}%` }}
                />
              </div>
            </div>
          </div>

          <textarea
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            rows={12}
            placeholder={`Optional Markdown for ~/.crustagent/${current.filename} — or run /interview in chat to draft it naturally.`}
            className="w-full rounded-2xl border border-[#262c36] bg-[#0d1117] p-3 font-mono text-xs leading-relaxed text-slate-200 placeholder:text-slate-500 focus:border-sky-400 focus:outline-none"
          />

          <div className="flex flex-wrap items-center justify-between gap-2">
            <span className="inline-flex items-center gap-1 font-mono text-[10px] text-slate-500">
              <Copy className="h-3 w-3" />
              Copy ~/.crustagent/{current.filename} to move across instances
            </span>
            <div className="flex items-center gap-2">
              {current.exists && (
                <button
                  type="button"
                  disabled={saving}
                  onClick={() => void handleDelete()}
                  className="inline-flex items-center gap-1 rounded-full border border-rose-500/30 bg-rose-500/10 px-3 py-1.5 text-[11px] font-medium text-rose-300 transition hover:bg-rose-500/20 disabled:opacity-40"
                >
                  <Trash2 className="h-3 w-3" />
                  Delete
                </button>
              )}
              <button
                type="button"
                disabled={saving || overCap || (!dirty && current.exists)}
                onClick={() => void handleSave()}
                className="inline-flex items-center gap-1 rounded-full bg-sky-500 px-3.5 py-1.5 text-[11px] font-semibold text-slate-950 transition hover:bg-sky-400 disabled:opacity-40"
              >
                <Save className="h-3 w-3" />
                {saving ? 'Saving...' : current.exists ? 'Save' : 'Create File'}
              </button>
            </div>
          </div>

          {status && (
            <div className={`rounded-xl px-3 py-2 text-[11px] ${status.kind === 'ok' ? 'bg-emerald-500/10 text-emerald-300' : 'bg-rose-500/10 text-rose-300'}`}>
              {status.text}
            </div>
          )}
        </div>
      )}
    </div>
  );
}
