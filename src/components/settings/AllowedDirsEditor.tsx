import { useEffect, useState } from 'react';
import { FolderPlus, ShieldCheck, Trash2, Terminal } from 'lucide-react';
import { formatIpcError, ipc } from '../../lib/ipc';
import type { PermissionMode, WorkspaceSettingsPayload } from '../../lib/types';

interface AllowedDirsEditorProps {
  workspaceId: string;
  workspaceName: string;
  hideModeOverride?: boolean;
  onModeChanged?: (mode: PermissionMode | null) => void;
}

export function AllowedDirsEditor({
  workspaceId,
  workspaceName,
  hideModeOverride = false,
  onModeChanged,
}: AllowedDirsEditorProps) {
  const [data, setData] = useState<WorkspaceSettingsPayload | null>(null);
  const [err, setErr] = useState<string | null>(null);

  const load = async () => {
    try {
      const payload = await ipc.getWorkspaceSettings(workspaceId);
      setData(payload);
      setErr(null);
    } catch (e) {
      setErr(formatIpcError(e));
    }
  };

  useEffect(() => {
    void load();
  }, [workspaceId]);

  const handleAddDir = async () => {
    try {
      const dir = await ipc.pickDirectory(`Allow external directory for ${workspaceName}`);
      if (!dir) return;
      await ipc.addAllowedExternalDir(workspaceId, dir);
      await load();
    } catch (e) {
      setErr(formatIpcError(e));
    }
  };

  const handleRemoveDir = async (dirId: string) => {
    try {
      await ipc.removeAllowedExternalDir(dirId);
      await load();
    } catch (e) {
      setErr(formatIpcError(e));
    }
  };

  const handleDeleteRule = async (ruleId: string) => {
    try {
      await ipc.deletePermissionRule(ruleId);
      await load();
    } catch (e) {
      setErr(formatIpcError(e));
    }
  };

  const handleModeOverride = async (mode: PermissionMode | null) => {
    try {
      await ipc.updateWorkspacePermissionMode(workspaceId, mode);
      await load();
      onModeChanged?.(mode);
    } catch (e) {
      setErr(formatIpcError(e));
    }
  };

  return (
    <div className="space-y-5">
      {err && (
        <div className="rounded-lg border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-300">
          {err}
        </div>
      )}

      {!hideModeOverride && (
        <div>
          <div className="mb-2 flex items-center gap-1.5 text-xs font-semibold text-slate-200">
            <ShieldCheck className="h-3.5 w-3.5 text-emerald-400" />
            <span>Workspace Permission Mode Override ({workspaceName})</span>
          </div>
          <div className="grid grid-cols-3 gap-2">
            {(
              [
                { val: null, label: 'Inherit Global' },
                { val: 'secure' as PermissionMode, label: 'Default' },
                { val: 'turbo' as PermissionMode, label: 'Turbo' },
              ] as const
            ).map((opt) => {
              const active = (data?.permission_mode_override ?? null) === opt.val;
              return (
                <button
                  key={String(opt.val)}
                  type="button"
                  onClick={() => void handleModeOverride(opt.val)}
                  className={`rounded-lg border px-3 py-2 text-xs font-medium transition ${
                    active
                      ? 'border-sky-400/50 bg-sky-500/15 text-sky-200'
                      : 'border-[#262c36] bg-[#0d1117] text-slate-400 hover:text-slate-200'
                  }`}
                >
                  {opt.label}
                </button>
              );
            })}
          </div>
        </div>
      )}

      {/* T13: Workspace Command-Hook Trust */}
      <div className="flex items-center justify-between gap-3 rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-2.5">
        <div>
          <div className="text-xs font-semibold text-slate-200">Trust Workspace Command Hooks</div>
          <p className="text-[11px] text-slate-400">
            Allow shell <code className="text-slate-300">"command"</code> hooks in{' '}
            <code className="text-slate-300">.crustagent/hooks/</code> (T13).
          </p>
        </div>
        <button
          type="button"
          onClick={async () => {
            try {
              await ipc.setWorkspaceHooksTrusted(workspaceId, !(data?.hooks_trusted ?? false));
              await load();
            } catch (e) {
              setErr(formatIpcError(e));
            }
          }}
          className={`shrink-0 rounded-lg border px-3 py-1.5 text-xs font-medium transition ${
            data?.hooks_trusted
              ? 'border-emerald-400/40 bg-emerald-500/15 text-emerald-200'
              : 'border-[#262c36] bg-[#131820] text-slate-400 hover:text-slate-200'
          }`}
        >
          {data?.hooks_trusted ? 'Trusted' : 'Untrusted'}
        </button>
      </div>

      {/* Allowed External Directories */}
      <div>
        <div className="mb-2 flex items-center justify-between">
          <div>
            <h4 className="text-xs font-semibold text-slate-200">Allowed External Directories</h4>
            <p className="text-[11px] text-slate-400">
              Reads and writes outside the workspace are always gated unless explicitly added here.
            </p>
          </div>
          <button
            type="button"
            onClick={() => void handleAddDir()}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs font-medium text-sky-300 transition hover:border-sky-400/40"
          >
            <FolderPlus className="h-3.5 w-3.5" />
            Add Folder
          </button>
        </div>

        <div className="space-y-1.5">
          {data?.allowed_dirs.length ? (
            data.allowed_dirs.map((d) => (
              <div
                key={d.id}
                className="flex items-center justify-between rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-2"
              >
                <span className="truncate font-mono text-xs text-slate-300">
                  {d.canonical_path}
                </span>
                <button
                  type="button"
                  onClick={() => void handleRemoveDir(d.id)}
                  className="ml-2 rounded p-1 text-slate-500 hover:bg-red-500/15 hover:text-red-300"
                  title="Remove directory"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))
          ) : (
            <div className="rounded-lg border border-dashed border-[#262c36] px-3 py-3 text-xs text-slate-500">
              No external directories allowed. Access is strictly confined to the workspace root.
            </div>
          )}
        </div>
      </div>

      {/* Saved Command Prefix Rules */}
      <div>
        <div className="mb-2 flex items-center gap-1.5 text-xs font-semibold text-slate-200">
          <Terminal className="h-3.5 w-3.5 text-sky-400" />
          <span>Saved Secure-Mode Command Prefix Rules</span>
        </div>
        <div className="space-y-1.5">
          {data?.prefix_rules.length ? (
            data.prefix_rules.map((r) => (
              <div
                key={r.id}
                className="flex items-center justify-between rounded-lg border border-[#262c36] bg-[#0d1117] px-3 py-1.5"
              >
                <code className="font-mono text-xs text-sky-300">{r.pattern}</code>
                <button
                  type="button"
                  onClick={() => void handleDeleteRule(r.id)}
                  className="rounded p-1 text-slate-500 hover:bg-red-500/15 hover:text-red-300"
                  title="Revoke prefix rule"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))
          ) : (
            <div className="rounded-lg border border-dashed border-[#262c36] px-3 py-2.5 text-xs text-slate-500">
              No saved command prefixes yet. Approve a command with "Always Allow" in Secure mode to add one.
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
