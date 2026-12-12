import { useCallback, useEffect, useState, type ReactNode } from 'react';
import { invoke } from '@tauri-apps/api/core';
import {
  AlertTriangle, BookOpen, Blocks, GitBranch, RefreshCw,
  ShieldAlert, ShieldCheck, Sparkles, Webhook,
} from 'lucide-react';
import { useWorkbenchStore } from '../../state/useWorkbenchStore';

type SubTab = 'rules' | 'workflows' | 'skills' | 'plugins' | 'hooks';

interface RuleItem {
  name?: string; scope: string; source_kind: string; path: string; trigger: string;
  description?: string | null; globs?: string | null; byte_len?: number; token_estimate?: number;
}
interface WorkflowItem {
  name: string; scope: string; description: string; argument_hint?: string | null; has_turbo?: boolean; path: string;
}
interface SkillItem {
  name: string; scope: string; description: string; argument_hint?: string | null; disable_model_invocation: boolean; path: string;
}
interface PluginItem {
  name: string; display_name?: string | null; version?: string | null; description?: string | null;
  scope: string; enabled: boolean; suggested_prompts?: string[]; ignored_hook_paths?: string[]; path: string;
}
interface HookItem {
  name: string; scope: string; event: string; hook_type: string;
  matcher?: string | null; decision?: string | null; path?: string | null;
}
interface CustomizationsOverview {
  rules: RuleItem[]; rules_total_tokens?: number; rules_token_cap?: number; rules_file_byte_cap?: number;
  workflows: WorkflowItem[]; skills: SkillItem[]; plugins: PluginItem[]; hooks: HookItem[]; hooks_trusted?: boolean;
}

const EMPTY_OVERVIEW: CustomizationsOverview = {
  rules: [], rules_total_tokens: 0, rules_token_cap: 16_000, rules_file_byte_cap: 24_000,
  workflows: [], skills: [], plugins: [], hooks: [], hooks_trusted: false,
};

const TRIGGER_STYLES: Record<string, string> = {
  always_on: 'border-emerald-400/30 bg-emerald-500/10 text-emerald-300',
  glob: 'border-sky-400/30 bg-sky-500/10 text-sky-300',
  manual: 'border-amber-400/30 bg-amber-500/10 text-amber-300',
  model_decision: 'border-purple-400/30 bg-purple-500/10 text-purple-300',
};

export function CustomizationsTab() {
  const { workspaces, activeWorkspaceId } = useWorkbenchStore();
  const activeWs = workspaces.find((w) => w.id === activeWorkspaceId) ?? null;
  const [subTab, setSubTab] = useState<SubTab>('rules');
  const [data, setData] = useState<CustomizationsOverview>(EMPTY_OVERVIEW);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const loadOverview = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const res = await invoke<CustomizationsOverview>('list_customizations_overview', {
        workspaceId: activeWorkspaceId ?? null,
      });
      setData({ ...EMPTY_OVERVIEW, ...res });
    } catch {
      /* IPC wired by orchestrator on merge; keep empty overview */
      setData(EMPTY_OVERVIEW);
    } finally {
      setLoading(false);
    }
  }, [activeWorkspaceId]);

  useEffect(() => {
    void loadOverview();
  }, [loadOverview]);

  const handleTogglePlugin = async (plugin: PluginItem) => {
    setError(null);
    try {
      await invoke('toggle_plugin', { pluginName: plugin.name, enabled: !plugin.enabled });
      await loadOverview();
    } catch (e) {
      setError(String(e));
    }
  };

  const handleToggleHooksTrust = async () => {
    if (!activeWorkspaceId) return;
    setError(null);
    try {
      await invoke('set_workspace_hooks_trusted', {
        workspaceId: activeWorkspaceId,
        trusted: !data.hooks_trusted,
      });
      await loadOverview();
    } catch (e) {
      setError(String(e));
    }
  };

  const tokenCap = data.rules_token_cap ?? 16_000;
  const fileByteCap = data.rules_file_byte_cap ?? 24_000;
  const totalTokens =
    data.rules_total_tokens ?? data.rules.reduce((acc, r) => acc + (r.token_estimate ?? 0), 0);
  const tokenPct = Math.min(100, Math.round((totalTokens / tokenCap) * 100));

  const tabs: { id: SubTab; label: string; count: number; icon: typeof BookOpen }[] = [
    { id: 'rules', label: 'Rules', count: data.rules.length, icon: BookOpen },
    { id: 'workflows', label: 'Workflows', count: data.workflows.length, icon: GitBranch },
    { id: 'skills', label: 'Skills', count: data.skills.length, icon: Sparkles },
    { id: 'plugins', label: 'Plugins', count: data.plugins.length, icon: Blocks },
    { id: 'hooks', label: 'Hooks', count: data.hooks.length, icon: Webhook },
  ];

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 className="text-sm font-semibold text-slate-100">Customizations &amp; Extensions</h3>
          <p className="mt-0.5 text-xs text-slate-400">
            {activeWs
              ? `Global (~/.crustagent) + Workspace (${activeWs.name})`
              : 'Global (~/.crustagent) — select a workspace for repo-local items'}
          </p>
        </div>
        <button
          type="button"
          onClick={() => void loadOverview()}
          disabled={loading}
          className="inline-flex items-center gap-1.5 rounded-lg border border-[#262c36] bg-[#0d1117] px-2.5 py-1.5 text-xs text-slate-300 transition hover:border-sky-400/40 disabled:opacity-50"
        >
          <RefreshCw className={`h-3.5 w-3.5 ${loading ? 'animate-spin' : ''}`} />
          <span>Refresh</span>
        </button>
      </div>

      <div className="flex flex-wrap gap-1.5 border-b border-[#262c36] pb-2.5">
        {tabs.map((t) => {
          const Icon = t.icon;
          return (
            <button
              key={t.id}
              type="button"
              onClick={() => setSubTab(t.id)}
              className={`inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-medium transition ${
                subTab === t.id
                  ? 'bg-[#212835] text-sky-300'
                  : 'text-slate-400 hover:bg-[#1a202b] hover:text-slate-200'
              }`}
            >
              <Icon className="h-3.5 w-3.5" />
              <span>{t.label}</span>
              <span className="rounded bg-[#0d1117] px-1.5 py-0.5 font-mono text-[10px] text-slate-400">
                {t.count}
              </span>
            </button>
          );
        })}
      </div>

      {error && (
        <div className="rounded-lg border border-red-400/30 bg-red-500/10 px-3 py-2 text-xs text-red-300">
          {error}
        </div>
      )}

      {subTab === 'rules' && (
        <div className="space-y-2.5">
          <div className="rounded-xl border border-[#262c36] bg-[#0d1117] p-3">
            <div className="flex items-center justify-between text-xs">
              <span className="font-medium text-slate-200">Rules Token Budget</span>
              <span className="font-mono text-[11px] text-slate-400">
                {totalTokens.toLocaleString()} / {(tokenCap / 1000).toFixed(0)}k tokens ·{' '}
                {Math.round(fileByteCap / 1000)} KB/file cap
              </span>
            </div>
            <div className="mt-2 h-1.5 w-full overflow-hidden rounded-full bg-[#1c2330]">
              <div
                className={`h-full transition-all ${tokenPct >= 90 ? 'bg-amber-400' : 'bg-emerald-400'}`}
                style={{ width: `${tokenPct}%` }}
              />
            </div>
          </div>
          {data.rules.length === 0 ? (
            <EmptyBox text="No rules discovered. Add CRUSTAGENT.md, AGENTS.md, or rules/*.md in ~/.crustagent/ or <workspace>/.crustagent/." />
          ) : (
            data.rules.map((r) => {
              const kb = r.byte_len !== undefined ? (r.byte_len / 1024).toFixed(1) : null;
              const cls = TRIGGER_STYLES[r.trigger] ?? 'border-[#262c36] bg-[#1c2330] text-slate-300';
              return (
                <ItemCard
                  key={r.path}
                  title={r.name ?? r.source_kind}
                  scope={r.scope}
                  right={kb !== null ? `${kb} KB / 24 KB` : undefined}
                  badges={<span className={`rounded border px-1.5 py-0.5 font-mono text-[10px] ${cls}`}>{r.trigger}</span>}
                  subtitle={r.globs ? `globs: ${r.globs}` : r.description}
                  path={r.path}
                />
              );
            })
          )}
        </div>
      )}

      {subTab === 'workflows' && (
        <div className="space-y-2">
          {data.workflows.length === 0 ? (
            <EmptyBox text="No workflows found. Add *.md files under ~/.crustagent/workflows/ or <workspace>/.crustagent/workflows/." />
          ) : (
            data.workflows.map((w) => (
              <ItemCard
                key={`${w.scope}:${w.name}`}
                title={`/${w.name}`}
                titleClass="text-teal-300"
                scope={w.scope}
                badges={
                  <>
                    {w.argument_hint && <span className="font-mono text-[10px] text-slate-500">{w.argument_hint}</span>}
                    {w.has_turbo && (
                      <span className="rounded border border-amber-400/30 bg-amber-500/10 px-1.5 py-0.5 font-mono text-[10px] text-amber-300">
                        // turbo
                      </span>
                    )}
                  </>
                }
                subtitle={w.description}
                path={w.path}
              />
            ))
          )}
        </div>
      )}

      {subTab === 'skills' && (
        <div className="space-y-2">
          {data.skills.length === 0 ? (
            <EmptyBox text="No skills found. Add <name>/SKILL.md under ~/.crustagent/skills/ or <workspace>/.crustagent/skills/." />
          ) : (
            data.skills.map((sk) => (
              <ItemCard
                key={`${sk.scope}:${sk.name}`}
                title={`/${sk.name}`}
                titleClass="text-purple-300"
                scope={sk.scope}
                badges={
                  <>
                    {sk.argument_hint && <span className="font-mono text-[10px] text-slate-500">{sk.argument_hint}</span>}
                    {sk.disable_model_invocation && (
                      <span className="rounded bg-[#1c2330] px-1.5 py-0.5 font-mono text-[10px] text-slate-400">
                        slash-only
                      </span>
                    )}
                  </>
                }
                subtitle={sk.description}
                path={sk.path}
              />
            ))
          )}
        </div>
      )}

      {subTab === 'plugins' && (
        <div className="space-y-2.5">
          {data.plugins.length === 0 ? (
            <EmptyBox text="No plugins installed. Drop plugin bundles into ~/.crustagent/plugins/ or <workspace>/.crustagent/plugins/." />
          ) : (
            data.plugins.map((pl) => (
              <div key={`${pl.scope}:${pl.name}`} className="rounded-xl border border-[#262c36] bg-[#0d1117] p-3.5 text-xs">
                <div className="flex items-start justify-between gap-3">
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-1.5">
                      <span className="font-semibold text-slate-100">{pl.display_name ?? pl.name}</span>
                      {pl.version && <span className="font-mono text-[10px] text-slate-500">v{pl.version}</span>}
                      <span className="rounded bg-[#1c2330] px-1.5 py-0.5 font-mono text-[10px] text-slate-400">{pl.scope}</span>
                    </div>
                    {pl.description && <p className="mt-1 text-slate-400">{pl.description}</p>}
                  </div>
                  <button
                    type="button"
                    onClick={() => void handleTogglePlugin(pl)}
                    className={`shrink-0 rounded-lg border px-2.5 py-1 text-[11px] font-semibold transition ${
                      pl.enabled
                        ? 'border-emerald-400/40 bg-emerald-500/15 text-emerald-300 hover:bg-emerald-500/25'
                        : 'border-[#262c36] bg-[#131820] text-slate-400 hover:text-slate-200'
                    }`}
                    title="Persists override in ~/.crustagent/config.json"
                  >
                    {pl.enabled ? 'Enabled' : 'Disabled'}
                  </button>
                </div>
                {(pl.ignored_hook_paths?.length ?? 0) > 0 && (
                  <div className="mt-2 inline-flex items-center gap-1.5 rounded-md border border-amber-400/30 bg-amber-500/10 px-2 py-1 text-[11px] text-amber-300">
                    <AlertTriangle className="h-3.5 w-3.5 shrink-0" />
                    <span>{pl.ignored_hook_paths?.length} hook file(s) ignored — plugins cannot register hooks</span>
                  </div>
                )}
                {pl.suggested_prompts && pl.suggested_prompts.length > 0 && (
                  <div className="mt-2 flex flex-wrap gap-1.5">
                    {pl.suggested_prompts.map((sp) => (
                      <span key={sp} className="rounded-md border border-[#262c36] bg-[#131820] px-2 py-0.5 font-mono text-[10px] text-sky-300">
                        {sp}
                      </span>
                    ))}
                  </div>
                )}
              </div>
            ))
          )}
        </div>
      )}

      {subTab === 'hooks' && (
        <div className="space-y-2.5">
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-[#262c36] bg-[#0d1117] p-3 text-xs">
            <div>
              <div className="font-medium text-slate-200">Cascade: System &rarr; Global &rarr; Workspace</div>
              <p className="mt-0.5 text-[11px] text-slate-400">
                Global &amp; rule hooks auto-run; workspace shell command hooks require trust (T13).
              </p>
            </div>
            {activeWs && (
              <button
                type="button"
                onClick={() => void handleToggleHooksTrust()}
                className={`inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-[11px] font-semibold transition ${
                  data.hooks_trusted
                    ? 'border-emerald-400/40 bg-emerald-500/15 text-emerald-300'
                    : 'border-amber-400/40 bg-amber-500/15 text-amber-300'
                }`}
              >
                {data.hooks_trusted ? <ShieldCheck className="h-3.5 w-3.5" /> : <ShieldAlert className="h-3.5 w-3.5" />}
                <span>{data.hooks_trusted ? 'Workspace Hooks Trusted' : 'Trust Workspace Hooks'}</span>
              </button>
            )}
          </div>
          {data.hooks.length === 0 ? (
            <EmptyBox text="No user hooks configured. Add *.json definitions under ~/.crustagent/hooks/ or <workspace>/.crustagent/hooks/." />
          ) : (
            data.hooks.map((h, i) => (
              <ItemCard
                key={`${h.scope}:${h.name}:${i}`}
                title={h.name}
                scope={h.scope}
                badges={
                  <>
                    <span className="rounded bg-[#1c2330] px-1.5 py-0.5 font-mono text-[10px] text-sky-300">{h.event}</span>
                    <span className="rounded bg-[#1c2330] px-1.5 py-0.5 font-mono text-[10px] text-slate-300">{h.hook_type}</span>
                  </>
                }
                subtitle={[h.matcher && `matcher: ${h.matcher}`, h.decision && `decision: ${h.decision}`].filter(Boolean).join(' · ') || null}
                path={h.path ?? undefined}
              />
            ))
          )}
        </div>
      )}
    </div>
  );
}

function ItemCard({
  title, titleClass = 'text-slate-100', scope, right, badges, subtitle, path,
}: {
  title: string; titleClass?: string; scope: string; right?: string;
  badges?: ReactNode; subtitle?: string | null; path?: string;
}) {
  return (
    <div className="rounded-xl border border-[#262c36] bg-[#0d1117] p-3 text-xs">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-1.5">
          <span className={`font-mono font-semibold ${titleClass}`}>{title}</span>
          {badges}
          <span className="rounded bg-[#1c2330] px-1.5 py-0.5 font-mono text-[10px] text-slate-400">{scope}</span>
        </div>
        {right && <span className="font-mono text-[10px] text-slate-400">{right}</span>}
      </div>
      {subtitle && <p className="mt-1 text-slate-400">{subtitle}</p>}
      {path && <p className="mt-1 truncate font-mono text-[10px] text-slate-500">{path}</p>}
    </div>
  );
}

function EmptyBox({ text }: { text: string }) {
  return (
    <div className="rounded-xl border border-dashed border-[#262c36] p-5 text-center text-xs text-slate-400">
      {text}
    </div>
  );
}
