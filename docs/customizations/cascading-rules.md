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

| Priority | Scope | Source Path(s) | Precedence & Fallback Behavior |
| :---: | :--- | :--- | :--- |
| **1** | `global_plugin` | `~/.crustagent/agent/plugins/<name>/rules/*.md` | Loaded only from **enabled** global plugins |
| **2** | `global` | `~/.crustagent/AGENTS.md` | Cross-harness global baseline rules |
| **3** | `global` | `~/.crustagent/CRUSTAGENT.md` & `~/.crustagent/agent/rules/*.md` | Overrides global `AGENTS.md`; sibling to optional `{IDENTITY,SOUL,USER,TOOLS}.md` |
| **4** | `workspace_plugin` | `<ws>/.crustagent/plugins/<name>/rules/*.md` | Loaded only from **enabled** workspace plugins |
| **5** | `workspace` | `<ws>/.crustagent/AGENTS.md` *(fallback: `<ws>/AGENTS.md`)* | If `<ws>/.crustagent/AGENTS.md` exists, it shadows root `<ws>/AGENTS.md`; otherwise root `AGENTS.md` loads |
| **6** | `workspace` | `<ws>/.crustagent/CRUSTAGENT.md` *(fallback: `<ws>/CRUSTAGENT.md`)* & `<ws>/.crustagent/rules/*.md` | **Highest precedence** — overrides every layer below |

::: tip Deduplication by Canonical Path
Every discovered rule path is canonicalized (`std::fs::canonicalize`) and deduplicated in a `HashSet`, so symlinks pointing to the same rule file are never injected twice.
:::

---

## 2. Modular Rule Frontmatter & All 4 Triggers

Standalone root files (`CRUSTAGENT.md` and `AGENTS.md`) automatically load as **`always_on`** with zero frontmatter needed.

Modular rules inside `rules/*.md` **must** declare an explicit `trigger:` key in YAML frontmatter (`customizations.rs:306–312`) so you never accidentally inject draft notes into every prompt:

### Example 1 — `glob` Trigger (Comma-Separated Globs)
```markdown
---
trigger: glob
globs: src/**/*.tsx, src/**/*.css
description: "Frontend pillbox & WebKitGTK CSS guardrails"
---

- Keep React components under 300 lines with nesting <= 3.
- Avoid `:has()` selectors when targeting older WebKitGTK builds.
```

::: warning Exact `globs:` Syntax (`customizations.rs:310–389`)
Write `globs:` as a **comma-separated string** (`globs: src/**/*.tsx, src/**/*.css` or `"src/**/*.tsx, src/**/*.css"`), **not** a YAML bracket list (`[...]`). And always include `trigger:` in modular `rules/*.md` files—files without `trigger:` are skipped during automatic discovery (unless explicitly invoked via `@rule:<filename-stem>`).
:::

### The 4 Rule Trigger Modes

| Trigger | Where It Injects | KV-Cache Impact | When to Use |
| :--- | :--- | :--- | :--- |
| **`always_on`** | `messages[0]` (`<user_rules>`) | **0% churn** (pinned in frozen prefix) | Non-negotiable project or personal invariants needed on every turn |
| **`glob`** | `<ADDITIONAL_METADATA>` turn tail | **0% prefix churn** (tail-only) | Language-, directory-, or layer-specific rules (`*.rs`, `src/components/**`) fired when active tool paths or `@file` mentions match |
| **`model_decision`** | Pointer in `messages[0]`; body on demand | **0% prefix churn** | Situational guidance listed as a 1-line pointer (`description`) so the agent knows it exists without paying full body tokens upfront |
| **`manual`** | `<ADDITIONAL_METADATA>` turn tail | **0% prefix churn** (tail-only) | Specialized checklists invoked explicitly in chat by typing **`@rule:<filename-stem>`** |

---

## 3. Sandboxed `@[label](path)` Includes & Plugin Variables

Rules can stay modular by inlining shared reference files using `@[label](path)` syntax (`expand_rule_includes`):

```markdown
---
trigger: always_on
description: "Core Rust error handling standards"
---

Follow our workspace error conventions:
@[Error Types](crates/crustagent-core/src/error.rs)
```

- **Resolution order:** Paths starting with `~/.crustagent/` resolve inside your CrustAgent home; relative paths check the rule file's own directory first, then the active workspace root.
- **Boundary & secret protection:** Every included target is canonicalized and verified to sit strictly inside the active workspace or `~/.crustagent/`—and `vault.enc` / `.vault.key` are **unconditionally blocked** (`[Include '...' blocked: outside workspace/home boundary]`).
- **Plugin variable substitution:** Rules inside enabled plugins automatically expand `${PLUGIN_ROOT}` (canonical plugin folder) and `${PLUGIN_DATA}` (`~/.crustagent/agent/plugin-data/<plugin-name>`).

---

## 4. Built-In Budget Protection (Zero Context Overflow)

CrustAgent enforces deterministic ceilings on rule loading (`customizations.rs:11–12, 355–369`):

- **Per-file cap:** `24,000` bytes (`MAX_RULE_FILE_BYTES`, clipped cleanly on UTF-8 character boundaries with `[Rule truncated at 24 KB limit]`).
- **Total active `always_on` budget:** `64,000` chars (`~16,000` tokens, `MAX_RULES_CHAR_BUDGET`).
- **Priority-first budget allocation (`demoted_to_pointer`):** Rules are sorted **highest priority first (`6 → 1`)**. If your combined `always_on` rules exceed `64,000` chars, lower-priority rules are cleanly demoted to 1-line pointers (`[scope | priority | path — description]`) rather than silently dropping workspace rules or overflowing the model's context window.
- Inspect every discovered rule, its trigger badge, priority, and a live `X / 16,000` token bar anytime in **Settings → Customizations → Rules**.
