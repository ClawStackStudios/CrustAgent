# CrustAgent

A lean, local-first desktop AI pair-programming harness built with **Tauri 2.0**, **Rust**, and **React/TypeScript**.

**CrustAgent** is built around the *core pair-programming loop*—focusing on the human–agent working relationship, tight trust boundaries, and durable session continuity rather than feature bloat.

> **Status:** Active `v0.0.0-alpha.1` development (**MIT Licensed**).

---

## Why CrustAgent?

Most agent harnesses accumulate sprawling feature sets that rarely participate in day-to-day pair programming. CrustAgent narrows its v1 scope to the exact loop that does the real work:

- **3-Pane Desktop Workbench**
  - **Left Sidebar:** Collapsible 52px icon rail, projects/workspaces (with first-class **Git worktree** support), Active ↔ Archived conversation switcher with Undo/Restore, conversation forking, and a portal 3-dot context menu.
  - **Center Pane:** Streaming chat with TipTap live-markdown & full-screen composer, collapsible thinking/reasoning blocks, pillbox code blocks & tool outcome chips, inline permission gate prompts, optional first-run **`FirstRunCard`** (`Test Model` + `/interview`), and a clickable **`CoreBudgetPill`** token meter.
  - **Right Side Panel:** Floating sheet with live sanitized Markdown renderer (GFM tables, syntax-highlighted code, Mermaid diagrams, diffs), read-only **Workspace Files** browser, interactive PTY **Terminal**, and an anatomical lateral **Brain Inspector** opening into a centered **Dream-Cloud** modal with the split-pane **Memory River**.
- **Optional Global Operating Identity & `/interview` (`~/.crustagent/`)**
  - Global-only optional Markdown files (`IDENTITY.md`, `SOUL.md`, `USER.md` fixed `≤4,000` chars, `TOOLS.md` environment-by-consent) sitting alongside `CRUSTAGENT.md` — never auto-created on boot, passively loaded at `CRUSTAGENT.md` level whenever any subset exists, and managed via `/interview` or **Settings → Identity & Profile**.
- **Trust-Boundary Permission Gate**
  - **Default** (`secure`) and **Turbo** modes (global preset + per-project override): Default gates workspace file edits and unwhitelisted commands; Turbo auto-allows workspace file edits while still requiring whitelist approval for terminal commands.
  - Optional Gephyros Socratic conscience / Decisions model sidecar.
  - Canonicalized workspace path confinement with opt-in per-project **Allowed External Directories**.
  - Injection-aware command prefix allowlists, a **Hard Safety Floor** (enforced even in Turbo mode), and a turn-level **web-taint guard** blocking unconfirmed writes to global identity or `promoted.md` after `web_fetch`/`web_search`.
- **Cohesive Memory & KV-Cache-Stable Context (`~/.crustagent/brain/`)**
  - **Single-source-of-truth Markdown + SQLite FTS5/graph** (zero embeddings, zero vector DB drift): per-session `story.md`, per-project `myStory.md`, global `promoted.md`, and `memory_search` / `memory_get` tools backed by a shared `≤1,500`-char labels-only index.
  - **Frozen KV-Cache Prefix + Delta-Deduped Tail (`prefix_cache.rs`):** `messages[0]` stays byte-identical across turns until `/compact` or config change, while live `story.md` orbit and `active_artifacts` emit in the tail only when changed.
  - First-class **Write → Reflect → Promote → Dream → Forget** lifecycle.
- **Context Resilience**
  - Token-aware automatic (~75–80%) and manual compaction with a pre-compaction Story Flush.
  - Built-in turn nudges plus user-defined **Custom Nudges** in Settings.
- **OpenRouter + OWASP API Key Hygiene**
  - Hardcoded app attribution (`X-OpenRouter-Title: CrustAgent`, `X-Title: CrustAgent`, `HTTP-Referer: https://crustagent.app`).
  - OS-native credential storage (`keyring`) with an optional AES-256-GCM encrypted local vault fallback (`vault.enc`), strict backend-only key isolation, `zeroize` memory hygiene, and automatic secret redaction across logs, errors, and tool output.

---

## Documentation

> **Interactive Docs Site (`docs/`):** Run **`npm run docs:dev`** (or `npm run docs:build`) to browse the full 17-page VitePress documentation site locally—covering philosophy, architecture, the 32-tool mode-lock matrix, Default vs. Turbo gates, metabolic memory, Automations, 9-tab Settings, and exact `plugin.json` / `hooks/*.json` schemas.

| Document | Purpose |
| :--- | :--- |
| [**`docs/` (VitePress Site)**](./docs/index.md) | Complete interactive documentation manual (`npm run docs:dev`). |
| [QUICKSTART.md](./QUICKSTART.md) | Prerequisites, build/run commands, and 5-step first-boot walkthrough. |
| [PHILOSOPHY.md](./PHILOSOPHY.md) | Outside-in philosophy of the human–agent development loop and why CrustAgent is opinionated by design. |
| [ARCHITECTURE.md](./ARCHITECTURE.md) | Technical blueprint: Tauri 2.0 / Rust module layout, SQLite schema, IPC contract, agent loop, and OWASP security design. |
| [SECURITY.md](./SECURITY.md) | Threat model, OWASP OpenRouter API key lifecycle, Default vs. Turbo permission boundaries, Hard Safety Floor, and release checklist. |
| [INTENT.md](./INTENT.md) | Founding `v0.0.0.1` product thesis, invariants, and v1 non-goals. |
| [TRAJECTORY.md](./TRAJECTORY.md) | Founding pre-code pathway trace across all 5 load-bearing subsystems and trap registry (`T1`–`T11`). |
| [PROJECT.md](./PROJECT.md) | Founding Milestone `v0.0.0.1` board tracking MVP Issues `#1`–`#13`. |

---

## v1 Scope Guardrails

To keep the core loop sharp and inspectable, the following are explicitly **out of scope** for `v0.0.0.1`:

- No MCP (Model Context Protocol) client/server
- No Sub-agents or multi-agent orchestration
- No Browser automation / embedded browser tooling
- No Cloud sync or multi-user authentication

*(Git worktrees **are** supported as first-class workspaces in `v0.0.0.1`.)*
