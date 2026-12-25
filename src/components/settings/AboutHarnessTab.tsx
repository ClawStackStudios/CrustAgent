import { useEffect, useState } from 'react';
import { Info } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { AppInfo } from '../../lib/types';

export function AboutHarnessTab() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    ipc
      .ping()
      .then((res) => {
        if (active) setInfo(res);
      })
      .catch((err: unknown) => {
        if (active) setError(formatIpcError(err));
      });
    return () => {
      active = false;
    };
  }, []);

  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-base font-semibold text-slate-100">About Harness</h3>
        <p className="mt-0.5 text-xs text-slate-400">
          Build version, license, and local runtime metadata for this CrustAgent installation.
        </p>
      </div>

      <section className="space-y-2">
        <div className="flex items-center gap-1.5">
          <Info className="h-3.5 w-3.5 text-slate-400" />
          <h4 className="text-xs font-semibold text-slate-200">Runtime &amp; Release</h4>
        </div>
        <div className="divide-y divide-[#262c36] rounded-xl border border-[#262c36] bg-[#0d1117]">
          {error && (
            <div className="px-4 py-3 text-xs text-rose-400">
              Failed to load harness metadata: {error}
            </div>
          )}
          {!error && !info && (
            <div className="px-4 py-3 text-xs text-slate-500">Loading harness info…</div>
          )}
          {info && (
            <>
              <InfoRow label="Harness Name" value={info.name} />
              <InfoRow label="Version" value={info.version} mono />
              <InfoRow label="License" value={info.license} mono />
              <InfoRow label="Platform" value={info.platform} mono />
              <InfoRow label="Brain Directory" value={info.brain_dir} mono truncate />
            </>
          )}
        </div>
      </section>
    </div>
  );
}

function InfoRow({
  label,
  value,
  mono = false,
  truncate = false,
}: {
  label: string;
  value: string;
  mono?: boolean;
  truncate?: boolean;
}) {
  return (
    <div className="flex items-center justify-between gap-4 px-4 py-2.5">
      <span className="shrink-0 text-xs font-medium text-slate-300">{label}</span>
      <span
        title={truncate ? value : undefined}
        className={`text-right text-xs text-slate-400 ${mono ? 'font-mono' : ''} ${
          truncate ? 'min-w-0 truncate' : ''
        }`}
      >
        {value}
      </span>
    </div>
  );
}
