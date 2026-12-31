# The `AGENTS.md` & `CRUSTAGENT.md` Cascading Flow

CrustAgent uses a deterministic **6-level priority cascade** (`crates/crustagent-core/src/brain/customizations.rs`) so you can layer global defaults, reusable plugins, and repo-specific overrides cleanly—**higher priority always wins on conflict, and `CRUSTAGENT.md` always overrides `AGENTS.md` at the same scope.**

---

## 1. The 6-Level Priority Cascade

```mermaid
flowchart TB
  P1["Priority 1 — Global Plugin Rules<br/>~/.crustagent/agent/plugins/&lt;name&gt;/rules/*.md"]
  P2["Priority 2 — Global AGENTS.md<br/>~/.crustagent/AGENTS.md"]
  P3["Priority 3 — Global CRUSTAGENT.md &amp; Modular Rules<br/>~/.crustagent/CRUSTAGENT.md · ~/.crustagent/agent/rules/*.md<br/>+ Sibling Global Identity (IDENTITY · SOUL · USER · TOOLS)"]
  P4["Priority 4 — Workspace Plugin Rules<br/>&lt;ws&gt;/.crustagent/plugins/&lt;name&gt;/rules/*.md"]
  P5["Priority 5 — Workspace AGENTS.md<br/>&lt;ws&gt;/.crustagent/AGENTS.md (fallback: &lt;ws&gt;/AGENTS.md)"]
  P6["Priority 6 (Highest) — Workspace CRUSTAGENT.md &amp; Modular Rules<br/>&lt;ws&gt;/.crustagent/CRUSTAGENT.md (fallback: &lt;ws&gt;/CRUSTAGENT.md)<br/>+ &lt;ws&gt;/.crustagent/rules/*.md"]

  P1 --> P2 --> P3 --> P4 --> P5 --> P6
```

| Priority | Scope | Source Path(s) | Precedence Rule |
| :---: | :--- | :--- | :--- |
| **1** | `global_plugin` | `~/.crustagent/agent/plugins/<name>/rules/*.md` | Only enabled global plugins |
| **2** | `global` | `~/.crustagent/AGENTS.md` | Shared cross-harness agent rules |
| **3** | `global` | `~/.crustagent/CRUSTAGENT.md` & `~/.crustagent/agent/rules/*.md` | Overrides global `AGENTS.md`; sibling to optional `{IDENTITY,SOUL,USER,TOOLS}.md` |
| **4** | `workspace_plugin` | `<ws>/.crustagent/plugins/<name>/rules/*.md` | Only enabled workspace plugins |
| **5** | `workspace` | `<ws>/.crustagent/AGENTS.md` *(or `<ws>/AGENTS.md`)* | Repo-wide agent instructions |
| **6** | `workspace` | `<ws>/.crustagent/CRUSTAGENT.md` *(or `<ws>/CRUSTAGENT.md`)* & `<ws>/.crustagent/rules/*.md` | **Highest precedence** — overrides every layer below |

---

## 2. Modular Rule Triggers (`always_on`, `glob`, `manual`)

Modular rules in `rules/*.md` support optional YAML frontmatter so you only pay tokens when a rule is actually relevant:

```markdown
---
trigger: glob
globs: ["src/**/*.tsx", "src/**/*.css"]
description: "Frontend pillbox & dark-theme styling guardrails"
---

- Keep React components under 300 lines.
- Never use `:has()` CSS selectors (WebKitGTK compatibility).
```

| Trigger | Where It Injects | When It Fires |
| :--- | :--- | :--- |
| **`always_on`** *(default)* | `messages[0]` (`<user_rules>`) | Every session in scope (frozen in KV-cache prefix) |
| **`glob`** | `<ADDITIONAL_METADATA>` turn tail | Automatically whenever active tool paths or `@file` mentions match `globs` |
| **`manual`** | `<ADDITIONAL_METADATA>` turn tail | Explicitly invoked in chat with `@rule:<filename-stem>` |

---

## 3. Built-In Budget Protection (Zero Overflow)

CrustAgent enforces strict hard ceilings on rule loading (`customizations.rs:11–12`):
- **Per-file cap:** `24,000` bytes (`MAX_RULE_FILE_BYTES`).
- **Total active rules budget:** `64,000` chars (`~16k` tokens, `MAX_RULES_CHAR_BUDGET`).
- **Automatic pointer demotion (`demoted_to_pointer`):** If your combined rules exceed the budget, lower-priority rules are cleanly demoted to concise 1-line pointers (`[scope | priority | path — description]`) instead of silently dropping rules or blowing up your context window.
- Inspect every active rule, its priority, and live token usage anytime in **Settings → Customizations**.
