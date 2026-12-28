import { useEffect, useRef, useState } from 'react';
import { Settings2, User } from 'lucide-react';
import { ipc, type GlobalCoreFileStatus } from '../../lib/ipc';
import { useSettingsStore } from '../../state/useSettingsStore';

interface CoreBudgetPillProps {
  totalTokens: number;
  contextLimit: number;
}

export function CoreBudgetPill({ totalTokens, contextLimit }: CoreBudgetPillProps) {
  const [open, setOpen] = useState(false);
  const [files, setFiles] = useState<GlobalCoreFileStatus[]>([]);
  const ref = useRef<HTMLDivElement>(null);
  const openModal = useSettingsStore((s) => s.openModal);

  useEffect(() => {
    if (!open) return;
    void ipc.readGlobalCoreFiles().then(setFiles).catch(() => setFiles([]));
    const onOutside = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false);
    };
    window.addEventListener('mousedown', onOutside);
    return () => window.removeEventListener('mousedown', onOutside);
  }, [open]);

  const pct = contextLimit > 0 ? Math.min(100, Math.round((totalTokens / contextLimit) * 100)) : 0;
  const nearLimit = pct >= 78;
  const totalCoreChars = files.reduce((acc, f) => acc + (f.exists ? Math.min(f.char_count, f.max_chars) : 0), 0);
  const estCoreTokens = Math.ceil(totalCoreChars / 3.5);
  const activeCount = files.filter((f) => f.exists).length;

  return (
    <div ref={ref} className="relative">
      <button
        type="button"
        onClick={() => setOpen((v) => !v)}
        className="flex items-center gap-2 rounded-full border border-[#262c36] bg-[#0d1117] px-2.5 py-1 transition hover:border-sky-400/50"
        title="Click to inspect global identity & prompt budget"
      >
        <div className="h-1.5 w-16 overflow-hidden rounded-full bg-[#262c36]">
          <div className={`h-full transition-all ${nearLimit ? 'bg-amber-400' : 'bg-emerald-400'}`} style={{ width: `${pct}%` }} />
        </div>
        <span className="font-mono text-[11px] text-slate-300">
          {pct}% · {Math.round(totalTokens / 1000)}k/{Math.round(contextLimit / 1000)}k
        </span>
      </button>

      {open && (
        <div className="absolute bottom-9 right-0 z-40 w-64 space-y-2.5 rounded-2xl border border-[#262c36] bg-[#131820]/95 p-3 shadow-2xl backdrop-blur-md">
          <div className="flex items-center justify-between">
            <span className="flex items-center gap-1.5 text-[11px] font-semibold text-slate-100">
              <User className="h-3.5 w-3.5 text-sky-400" />
              Global Identity ({activeCount}/4)
            </span>
            <span className="font-mono text-[10px] text-slate-400">~{estCoreTokens} tok</span>
          </div>

          <div className="space-y-1.5">
            {files.map((f) => {
              const ratio = f.max_chars > 0 ? Math.min(100, Math.round((f.char_count / f.max_chars) * 100)) : 0;
              const barColor = f.truncated ? 'bg-rose-400' : f.near_limit ? 'bg-amber-400' : 'bg-emerald-400';
              return (
                <div key={f.filename} className="space-y-0.5">
                  <div className="flex justify-between font-mono text-[10px]">
                    <span className={f.exists ? 'text-slate-200' : 'text-slate-500'}>{f.filename}</span>
                    <span className={f.truncated ? 'text-rose-400' : f.exists ? 'text-slate-400' : 'text-slate-600'}>
                      {f.exists ? `${f.char_count}/${f.max_chars}` : 'absent'}
                    </span>
                  </div>
                  <div className="h-1 w-full overflow-hidden rounded-full bg-[#262c36]">
                    <div className={`h-full ${f.exists ? barColor : 'bg-transparent'}`} style={{ width: `${f.exists ? ratio : 0}%` }} />
                  </div>
                </div>
              );
            })}
          </div>

          <button
            type="button"
            onClick={() => { setOpen(false); openModal('identity'); }}
            className="flex w-full items-center justify-center gap-1.5 rounded-full border border-[#262c36] bg-[#0d1117] px-2.5 py-1 text-[11px] font-medium text-slate-200 transition hover:border-sky-400/50 hover:text-sky-200"
          >
            <Settings2 className="h-3 w-3" />
            Manage Identity &amp; Profile
          </button>
        </div>
      )}
    </div>
  );
}
