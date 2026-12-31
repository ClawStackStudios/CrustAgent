# Skills, Workflows & the 4-Tier `/` Router

CrustAgent unifies built-in harness modes, repeatable step-by-step runbooks (**Workflows**), and progressive-disclosure capabilities (**Skills**) behind one deterministic slash router (`crates/crustagent-core/src/loop_engine/session_lock.rs`).

---

## 1. The 4-Tier Slash Command Router

When you type `/<command> [args]` in the composer (or select from the live `/` autocomplete menu), CrustAgent resolves it in strict precedence order:

```mermaid
flowchart LR
  In["User types /name [args]"] --> T1["Tier 1: Built-In<br/>/goal · /cancel-goal · /plan · /distill<br/>/session-open · /compact · /dream"]
  T1 -->|"No match"| T2["Tier 2: Workflow<br/>workflows/*.md<br/>(Workspace &gt; Global &gt; Plugin)"]
  T2 -->|"No match"| T3["Tier 3: Skill<br/>skills/&lt;name&gt;/SKILL.md<br/>(Workspace &gt; Global &gt; Plugin)"]
  T3 -->|"No match"| T4["Tier 4: Plain Text<br/>Sent directly to LLM"]
```

- **Tier 1 (Built-In Engine Modes):** Activate deterministic Rust state locks (`PlanMode::Locked`, `ReconstructionLocked`, `GoalStatus::Active`, compaction, or the Background Dreamer).
- **Tier 2 (Workflows):** Explicit user-invoked runbooks (`/<workflow-name>` or `/<plugin>:<workflow-name>`).
- **Tier 3 (Skills):** Domain procedures (`/<skill-name>`, e.g., `/interview` or `/story`) that can *also* be loaded on demand by the model via `read_skill(name)` unless `disable-model-invocation: true` is set.
- **Tier 4 (Plain Text):** Unrecognized `/...` strings pass cleanly to the model without erroring out.

---

## 2. Skills (`skills/<name>/SKILL.md` — Progressive Disclosure)

Skills teach the agent *how* to carry out specialized workflows without inflating `messages[0]` with thousands of instruction tokens on turns that don't need them.

- **4-Level Discovery Precedence (higher overrides lower on name collision):**
  1. Enabled Global Plugins (`~/.crustagent/agent/plugins/<p>/skills/<name>/SKILL.md`)
  2. Global Skills (`~/.crustagent/agent/skills/<name>/SKILL.md`)
  3. Enabled Workspace Plugins (`<ws>/.crustagent/plugins/<p>/skills/<name>/SKILL.md`)
  4. Workspace Skills (`<ws>/.crustagent/skills/<name>/SKILL.md` — **wins**)
- **Seeded on First Boot:** `interview`, `session-open`, `session-close`, and `story`.
- **KV-Cache Friendly:** `messages[0]` lists only each skill's 1-line summary (`name`, `description`, `argument-hint`, `path`). The full `SKILL.md` body injects into `<INVOKED_SKILL>` in `<ADDITIONAL_METADATA>` **only** on the turn you invoke `/<name>` (or via `read_skill` tool result).

### Complete `SKILL.md` Example
```markdown
---
name: db-migration
description: "Author and verify a forward-only SQLite migration in crustagent-core."
argument-hint: "[migration-name]"
disable-model-invocation: false
---

## Preconditions
1. Read `crates/crustagent-core/src/brain/db.rs` and check `LATEST_MIGRATION_VERSION`.
2. Never edit an already-shipped migration number; allocate `LATEST_MIGRATION_VERSION + 1`.

## Steps
1. Prefer additive `ALTER TABLE ... ADD COLUMN` over table rebuilds (`T14` cascade safety).
2. Add an upgrade test starting from the prior schema version.
3. Run `cargo test -p crustagent-core brain::db` and report the exact output.
```

---

## 3. Workflows (`workflows/*.md` — Explicit Runbooks)

Workflows are human-triggered runbooks for repeatable multi-step checklists (deploys, release audits, repo hygiene):

- **Discovery Precedence:** Enabled Plugins (`/<plugin>:<stem>`) → Global (`~/.crustagent/agent/workflows/<stem>.md`) → Workspace (`<ws>/.crustagent/workflows/<stem>.md` — **wins**).

### Complete `workflows/release-audit.md` Example
```markdown
---
description: "Verify versions, production bundles, and security tests before tagging."
argument-hint: "[target-version]"
---

1. Check that `Cargo.toml`, `package.json`, and `src-tauri/tauri.conf.json` match `$ARGUMENTS`.
// turbo
2. Run `npm run typecheck && npm run build && npm run docs:build`.
3. Run `cargo test --workspace` and summarize any unverified live UI surfaces.
```

### How `// turbo` and `// turbo-all` Bow to Your Permission Mode
Workflows may include `// turbo` (single step) or `// turbo-all` annotations, **but workflows never escalate privileges beyond your workspace's active permission mode (`brain/workflows.rs:35–43`)**:
- In **Default (`secure`) mode:** `// turbo` annotations are **advisory only**—file edits and unwhitelisted commands still prompt cleanly.
- In **Turbo mode:** Workspace file edits and artifacts auto-run, while **terminal commands still require saved whitelist prefixes** and the Hard Safety Floor / `.git/**` / web / taint boundaries remain active.

---

## 4. Which Customization Should I Use?

| Need | Right Primitive | Why |
| :--- | :--- | :--- |
| Always-true coding or architectural constraint | **Rule** (`CRUSTAGENT.md`, `AGENTS.md`, or `rules/*.md`) | Enforced passively (`always_on` or `glob`) without typing a slash command |
| Domain procedure the agent should load *when relevant* (or via `/name`) | **Skill** (`skills/<name>/SKILL.md`) | Costs ~1 line in `messages[0]`; full body loads only when needed |
| Explicit step-by-step checklist *only you* trigger via `/name` | **Workflow** (`workflows/<name>.md`) | Never self-invoked by the model; runs as a structured runbook |
| Deterministic pre/post-tool block, gate, or audit script | **Hook** (`hooks/*.json`) | Enforced by Rust (`rule` or `command`), independent of model compliance |
| Shareable bundle of rules + skills + workflows (+ opt-in hooks) | **Plugin** (`plugins/<name>/plugin.json`) | Single enable/disable toggle in **Settings → Customizations** |
