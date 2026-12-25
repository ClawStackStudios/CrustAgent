# `proactive-dev-ksd` — Proactive Developer & Persistent Brain Plugin

A self-contained, zero-dependency Antigravity plugin that turns a coding agent from a passive, session-amnesiac assistant into a **proactive senior developer** with mechanical guardrails and persistent, Git-isolated project memory.

## Why It Exists
AI coding agents typically fail in two repeatable ways on real projects:
1. **Fast-and-wrong edits:** Modifying code without reading callers, stopping without running tests, letting files sprawl, or accidentally clobbering history and leaking secrets.
2. **Session amnesia & context rot:** Forgetting past architectural decisions between sessions — or dumping everything into giant markdown logs that degrade context quality.

`proactive-dev-ksd` solves both with **executable lifecycle hooks** (not just prose rules) and an **optional, self-contained `.agents/brain/` memory repo** that stays completely separate from your project's Git history.

---

## Day-1 Quickstart

### 1. What Works Automatically on Drop-In (No `.agents/brain/` Required)
Place this folder in `.agents/plugins/proactive-dev-ksd/` (workspace scope) or `~/.gemini/config/plugins/proactive-dev-ksd/` (global). Immediately — with zero setup — the plugin provides:
- **Cold-boot situational brief:** Injects live Git branch/HEAD/dirty status on turn 1 (zero spam on quiet turns).
- **Mechanical safety guards (`PreToolUse`):** Blocks direct writes inside `.git/`, blocks secrets written into brain notes, blocks full-file overwrites of append-only logs, and prompts before destructive shell commands (`rm -rf /`, `git reset --hard`, `git push --force main`).
- **Live craft alerts (`PostToolUse` → `PreInvocation`):** Warns when a **code file** (Markdown/docs excluded) crosses `300` lines or `3` levels of control-flow nesting, and triggers a pause-and-trace reflection after `2+` consecutive failing commands.
- **1-strike verification gate (`Stop`):** If code files were edited with no passing test/build/audit command afterward, nudges once to verify and self-reflect (zero ceremony on Q&A or docs-only turns; never loops).

### 2. Optional: Enable Persistent Dual-Git Memory (`.agents/brain/`)
If you want the agent to remember decisions, lessons, and patterns across sessions without polluting your project's Git history, run once in your repo:
```bash
python3 .agents/plugins/proactive-dev-ksd/scripts/brain_init.py --workspace .
```
This idempotently creates the **12-file Core Brain Contract** (8 root registers + 4 `long-term/*.md` registers), initializes `.agents/brain/` as its **own local Git repository** (`git -C .agents/brain ...`), and adds `.agents/brain/` to your project's `.gitignore`.

### 3. The 4 Day-to-Day Workflows That Matter Most
You don't need to memorize all 19 skills — start with these four:
- **Before non-trivial work:** `/pre-work-assumptions` (3-rung pre-cut check; escalates to the 19-rung ladder in `craft-loop-19-rung` if work spans >1 phase).
- **Before claiming done:** `/post-work-reflection` (care-and-pride audit) or `/blind-audit` (isolated adversarial check backed by SHA-256 `evidence.py` receipts).
- **End of a meaningful session:** `/story` (records what happened and why in `myStory.md` + `decisionsMade.md`).
- **Periodic memory maintenance:** `/dream` (isolated `dreamer` consolidates drafts & promotes `≥3`-validated patterns into `long-term/`) → `/wake` (weaves priorities into `activeContext.md`) → `/forget` (isolated `forgetter` silences old traces into `dissolved.md` on a bespoke brain branch, returning only an opaque count receipt).

---

## Architecture & Bundled Components

| Component | Path | Role |
| :--- | :--- | :--- |
| **Manifest** | `plugin.json` | Antigravity plugin declaration (`v0.0.0-alpha.1`) |
| **Always-On Rules (2)** | `rules/AGENTS.md` + `rules/brain-git-isolation.md` | Compressed senior-developer invariants + strict Project Git vs. Brain Git (`git -C .agents/brain`) separation |
| **Lifecycle Hooks (4)** | `hooks.json` + `scripts/hook_*.py` | `PreInvocation` cold-boot/delta nudges, `PreToolUse` safety/append-only guards, `PostToolUse` LOC/nesting/failure tracker, 1-strike `Stop` verification gate |
| **Standalone CLIs (3)** | `scripts/brain_init.py`, `ksd_audit.py`, `evidence.py` | 12-file + dual-Git scaffolder; `<300` LOC / `<=3` nesting / brain-hygiene auditor; SHA-256 code-slice evidence capture & staleness verifier |
| **Isolated Sub-Agents (3)** | `agents/{dreamer,forgetter,blind-auditor}/agent.md` | Offline consolidation (`dreamer`, read-only), blind autonomous forgetting (`forgetter`, read-write on bespoke brain branch), and unanchored verification (`blind-auditor`, read-only) |
| **On-Demand Skills (19)** | `skills/*/SKILL.md` | **Craft & Verification:** `pre-work-assumptions`, `craft-loop-19-rung`, `destination-verify-audit`, `post-work-reflection`, `blind-audit`, `planning`, `deep-planning`, `deep-learning`, `skill-seed-distill` · **Memory & Lifecycle:** `memory-handoff-molt`, `memory`, `story`, `dreaming`, `waking-up`, `forgetting`, `long-term-memory`, `remembering`, `reflecting`, `migrations` |
| **Test Suites (3)** | `scripts/test_{plugin,metrics_and_audit,brain_contract}.py` | Automated tests covering all 19 skills, 3 agents, 2 rules, hook contracts, `<300` LOC / `<=3` nesting enforcement, `evidence.py`, and dual-Git brain contracts |

---

## Verification & Global Promotion

```bash
# Run all plugin self-tests
python3 -m unittest discover -s .agents/plugins/proactive-dev-ksd/scripts -p "test_*.py" -v

# Audit any workspace (use --strict for CI exit codes)
python3 .agents/plugins/proactive-dev-ksd/scripts/ksd_audit.py --workspace .
```

**Global installation (optional):** Copy or symlink this folder into `~/.gemini/config/plugins/proactive-dev-ksd/`. For native sub-agent auto-discovery across all repos, also symlink `agents/{dreamer,forgetter,blind-auditor}` into `~/.gemini/config/agents/` (otherwise skills register them dynamically via `define_subagent`).
