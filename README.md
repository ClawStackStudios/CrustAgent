# CrustAgent

A lean, local-first desktop AI pair-programming harness built with **Tauri 2.0**, **Rust**, and **React/TypeScript**.

**CrustAgent** reverse-engineers and distills the *core pair-programming loop* of Google's Antigravity harness—focusing on the human–agent working relationship, tight trust boundaries, and durable session continuity rather than feature bloat.

> **Status:** Active pre-release development toward **Milestone `v0.0.0.1` (MVP)**.

---

## Why CrustAgent?

Most agent harnesses accumulate sprawling feature sets that rarely participate in day-to-day pair programming. CrustAgent narrows its v1 scope to the exact loop that does the real work:

- **3-Pane Desktop Workbench**
  - **Left Sidebar:** Projects/workspaces (with first-class **Git worktree** support) and per-project conversation history.
  - **Center Pane:** Streaming chat with collapsible thinking/reasoning blocks, structured tool activity cards (`toolSummary` / `toolAction`), inline permission gate prompts, and live token/context metering.
  - **Right Side Panel:** Live sanitized Markdown renderer for conversation artifacts (GFM tables, syntax-highlighted code, Mermaid diagrams, diffs) plus a live **Brain Inspector**.
- **Trust-Boundary Permission Gate**
  - **Secure** and **Turbo** modes (global default + per-project override).
  - Canonicalized workspace path confinement with opt-in per-project **Allowed External Directories**.
  - Injection-aware command prefix allowlists in Secure mode.
  - A **Hard Safety Floor** (enforced even in Turbo mode) that always gates catastrophic commands and out-of-boundary access.
- **Living Two-Tier Brain & Story (`~/.crustagent/brain/`)**
  - **Tier 1:** Per-project working story (`myStory.md`) capturing the active trail so a fresh session can pick up cold.
  - **Tier 2:** Global promoted memory (`global/promoted.md`) for durable habits, preferences, and invariants.
  - First-class **Write → Reflect → Promote → Forget (hard delete)** lifecycle.
- **Context Resilience**
  - Token-aware automatic (~75–80%) and manual compaction with a pre-compaction Story Flush.
  - Built-in non-configurable turn nudges plus user-defined **Custom Nudges** in Settings.
- **OpenRouter + OWASP API Key Hygiene**
  - Hardcoded app attribution (`X-OpenRouter-Title: CrustAgent`, `X-Title: CrustAgent`, `HTTP-Referer: https://crustagent.app`).
  - OS-native credential storage (`keyring`), strict backend-only key isolation (raw key never enters the WebView), `zeroize` memory hygiene, and automatic secret redaction across logs, errors, and tool output.

---

## Documentation

| Document | Purpose |
| :--- | :--- |
| [QUICKSTART.md](./QUICKSTART.md) | Prerequisites, build/run commands, and 5-step first-boot walkthrough. |
| [PHILOSOPHY.md](./PHILOSOPHY.md) | Outside-in philosophy of the human–agent development loop and why CrustAgent is opinionated by design. |
| [INTENT.md](./INTENT.md) | Product thesis, core invariants, permission matrix, brain lifecycle, and v1 non-goals. |
| [ARCHITECTURE.md](./ARCHITECTURE.md) | Technical blueprint: Tauri 2.0 / Rust module layout, SQLite schema, IPC contract, agent loop, and OWASP security design. |
| [SECURITY.md](./SECURITY.md) | Threat model, OWASP OpenRouter API key lifecycle, in-app permission boundaries, Hard Safety Floor, and release security checklist. |
| [TRAJECTORY.md](./TRAJECTORY.md) | Deep end-to-end pathway trace across all 5 load-bearing subsystems, pre-code trap registry (T1–T11), and reconciled SQLite schema. |
| [PROJECT.md](./PROJECT.md) | Living GitHub-style Milestone `v0.0.0.1` board tracking Issues `#1`–`#13` and build workflow. |

---

## v1 Scope Guardrails

To keep the core loop sharp and inspectable, the following are explicitly **out of scope** for `v0.0.0.1`:

- No MCP (Model Context Protocol) client/server
- No Sub-agents or multi-agent orchestration
- No Browser automation / embedded browser tooling
- No Cloud sync or multi-user authentication

*(Git worktrees **are** supported as first-class workspaces in `v0.0.0.1`.)*
