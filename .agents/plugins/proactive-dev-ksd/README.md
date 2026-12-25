# `proactive-dev-ksd` — Self-Contained Executable Knowledge System Development Plugin

Compiled by reverse-engineering **135 conversations** across `CrustAgent`, `HermitCloud`, `ShellGuard*`, `OpenJournal`, `context-engineering`, `ClawKeys`, and `CaraBase`, unified with the 6-pillar neuroscience-grounded cognitive memory loop (`memory` → `/story` → `/dream` → `/wake` → `/forget` + `long-term-memory`) and frozen-weight closed-loop learning (`pre-work-assumptions`: Predict → Scar Retrieval → Structural Map → Contrast).

## What It Bundles

| Component | Path | Role |
| :--- | :--- | :--- |
| **Manifest** | `plugin.json` | Antigravity plugin declaration (`v1.1.0`) |
| **Always-On Seed Rules** | `rules/AGENTS.md` | ~3.6 KB compressed proactive developer invariants (`skill-seed` format) |
| **Executable Lifecycle Hooks** | `hooks.json` + `scripts/hook_*.py` | Cold-boot situational + cognitive memory brief, `.git/` + append-only register + brain-secret guards, consecutive-failure friction detector, `>300` LOC & `>3` nesting alerts, and 1-strike loop-safe post-edit verification gate |
| **Executable Audit, Brain & Evidence CLIs** | `scripts/ksd_audit.py` + `scripts/brain_init.py` + `scripts/evidence.py` | Scans any workspace for `>300` LOC violations, `>3` nesting depth, `TODO(uncertainty)` / `shortcut:` markers, 12-file Brain Contract casing/hygiene, secret leaks, and git drift; idempotently scaffolds the 12-file Core Brain; captures/verifies SHA-256 `path:start-end` code evidence receipts |
| **Isolated Sub-Agents (3)** | `agents/{dreamer,forgetter,blind-auditor}/agent.md` | Read-only offline consolidation (`dreamer`), autonomous blind `Latent → Silent` forgetting (`forgetter`, executes on bespoke branch & returns opaque count receipt), and explicit user-triggered blind adversarial verification (`blind-auditor`). Auto-discovered when symlinked into `.agents/agents/`, or dynamically registered on-the-fly via `define_subagent` in any fresh workspace |
| **On-Demand Skills (19)** | `skills/*/SKILL.md` | Core KSD (`craft-loop-19-rung`, `destination-verify-audit`, `blind-audit`, `memory-handoff-molt`, `skill-seed-distill`), 6-Pillar Memory (`memory`, `story`, `dreaming`, `waking-up`, `forgetting`, `long-term-memory`, `remembering`, `reflecting`, `migrations`), and Planning/Learning (`planning`, `deep-planning`, `deep-learning`, `pre-work-assumptions`, `post-work-reflection`) |
| **Automated Test Suites** | `scripts/test_plugin.py` + `scripts/test_metrics_and_audit.py` | Validates all 19 skill frontmatters, bundled agents, `<300` LOC & `<=3` nesting across plugin scripts, hook contracts, append-only clobber guards, 1-strike loop safety, evidence capture/staleness, and CLI auditing |

## Running Verification & Audit

```bash
# Run the plugin's self-test suites
python3 -m unittest discover -s .agents/plugins/proactive-dev-ksd/scripts -p "test_*.py" -v

# Run the KSD audit CLI against any workspace
python3 .agents/plugins/proactive-dev-ksd/scripts/ksd_audit.py --workspace .

# Idempotently scaffold the 12-file Core Brain Contract in any repo
python3 .agents/plugins/proactive-dev-ksd/scripts/brain_init.py --workspace .
```

## Promoting Globally (Optional)
This plugin is automatically discovered at **Workspace Priority (#1)** in `.agents/plugins/proactive-dev-ksd/`. To enable it across **all** workspaces on this machine, copy or symlink the folder into `~/.gemini/config/plugins/proactive-dev-ksd/` (and optionally symlink `agents/{dreamer,forgetter}` into `~/.gemini/config/agents/` for native auto-discovery).
