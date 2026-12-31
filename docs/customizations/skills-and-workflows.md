# Skills, Workflows & the 4-Tier `/` Router

CrustAgent unifies built-in harness commands, repeatable runbooks (**Workflows**), and progressive-disclosure capabilities (**Skills**) behind one deterministic slash router (`loop_engine/session_lock.rs`).

---

## 1. The 4-Tier Slash Command Router

When you type `/<command>` in the composer, CrustAgent resolves it in strict precedence order:

```mermaid
flowchart LR
  In["User types /name [args]"] --> T1["Tier 1: Built-In<br/>/goal · /cancel-goal · /plan<br/>/session-open · /compact · /dream · /distill"]
  T1 -->|"No match"| T2["Tier 2: Workflow<br/>workflows/*.md<br/>(Workspace &gt; Global &gt; Plugin)"]
  T2 -->|"No match"| T3["Tier 3: Skill<br/>skills/&lt;name&gt;/SKILL.md<br/>(Workspace &gt; Global &gt; Plugin)"]
  T3 -->|"No match"| T4["Tier 4: Plain Text<br/>Sent directly to LLM"]
```

---

## 2. Skills (`SKILL.md` — Progressive Disclosure)

Skills teach the agent *how* to execute specialized procedures without stuffing their full instructions into `messages[0]` on every turn.

- **Discovery roots (higher overrides lower):**
  1. Enabled Global Plugins (`~/.crustagent/agent/plugins/<p>/skills/`)
  2. Global Skills (`~/.crustagent/agent/skills/<name>/SKILL.md`)
  3. Enabled Workspace Plugins (`<ws>/.crustagent/plugins/<p>/skills/`)
  4. Workspace Skills (`<ws>/.crustagent/skills/<name>/SKILL.md`)
- **Seeded on boot:** `interview`, `session-open`, `session-close`, and `story`.
- **Zero steady-state bloat:** Only each skill's `name`, `description`, `argument-hint`, and `path` appear in `messages[0]`. The full body loads into `<INVOKED_SKILL>` in the dynamic tail **only** when invoked via `/<name>` or `read_skill`.

### Example `SKILL.md`
```markdown
---
name: release-check
description: "Run pre-release version, changelog, and test verification."
argument-hint: "[version-tag]"
disable-model-invocation: false
---

## Steps
1. Verify `package.json` and `Cargo.toml` versions match.
2. Run `npm run build` and `cargo test --workspace`.
3. Report exact command outputs before tagging.
```

*(Set `disable-model-invocation: true` if a skill should only run when the human explicitly types `/<name>`.)*

---

## 3. Workflows (`workflows/*.md` — Explicit Runbooks)

Workflows are step-by-step runbooks discovered from:
1. Enabled plugins (namespaced as `<plugin>:<name>`)
2. Global (`~/.crustagent/agent/workflows/*.md`)
3. Workspace (`<ws>/.crustagent/workflows/*.md` — highest precedence)

### `// turbo` and `// turbo-all` Annotations
Workflows may annotate steps with `// turbo` or `// turbo-all`, **but workflows strictly bow to your active workspace permission mode (`brain/workflows.rs:35–43`)**:
- In **Default (`secure`) mode:** `// turbo` and `// turbo-all` are **advisory only**—they never bypass file-edit gates, terminal whitelists, Hard Safety Floor, or workspace/web boundaries.
- In **Turbo mode:** In-workspace file edits and artifacts auto-run, while **terminal commands still require whitelist approval** and all Hard Safety Floor / `.git/**` / web / boundary gates remain enforced.
