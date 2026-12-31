# CrustAgent `v0.0.0.1`

First alpha release of **CrustAgent** — a lean, local-first desktop AI pair-programming harness built with **Tauri 2.0**, **Rust**, and **React 19 / TypeScript**.

---

## Highlights

### Security Before the Cut
- **2-Mode Permission Contract (`Default` vs. `Turbo`):** `Default` (`secure`) gates workspace file edits and unwhitelisted terminal commands; `Turbo` auto-allows routine in-workspace file edits while **still requiring saved injection-guarded whitelist prefixes for terminal commands**, `.git/**` protection, outside-boundary gates, and the Hard Safety Floor.
- **OWASP OpenRouter Key Isolation:** Keys live in your OS Keyring (or AES-256-GCM `vault.enc` fallback on headless Linux/WSL2/containers) inside `zeroize`-protected Rust memory—never entering WebView JavaScript memory, `localStorage`, or SQLite—paired with earliest-boot secret redaction.
- **Outbound Network & Write-Path Hardening:** HTTPS-only `web_fetch` / zero-key `web_search` with DNS-pinned anti-SSRF protection, hop-by-hop redirect validation, and a turn-level **Web-Taint Guard** gating persistent identity/memory writes after web reads.

### Context Shaping & Metabolic Memory
- **Frozen KV-Cache Prefix + Delta-Deduped Tail (`prefix_cache.rs`):** Pins `messages[0]` per compaction epoch while emitting live `story.md` orbit and `active_artifacts` in `<ADDITIONAL_METADATA>` only when their hash changes.
- **Zero-Embedding SQLite FTS5 + Markdown:** Single-source-of-truth Markdown (`story.md`, `myStory.md`, `global/promoted.md`) indexed in SQLite FTS5 (`memory_search`, `memory_get`, `≤1,500`-char labels-only map) with `Permastore / Hot / Warm / Cold / Silent` retrieval states.
- **Global Identity by Consent (`/interview`):** Optional `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` quartet—never auto-created on boot, passively loaded when present, and initialized conversationally via `/interview`.

### 3-Pane Workbench, Tools & Automation
- **32 Built-In Tools & Mode Locks:** Explicit `Normal` (`32`), `PlanLocked` (`24` for `/plan` & `/distill`), and `ReconstructionLocked` (`14` for `/session-open`) enforcement, persistent shells (`run_persistent`), detached background tasks (`manage_task`), and `/goal` SQLite `tool_runs` evidence verification.
- **Desktop Workbench & Anatomical Brain:** Collapsible 52px rail, first-class Git worktrees, Active ↔ Archived chat switcher, transactional conversation forking, TipTap live-markdown + full-screen composer, interactive PTY terminal, safe read-only Git diffs, per-line artifact review comments, and the 3-region Anatomical Brain + **Memory River**.
- **Recurring Automations, Customizations & Docs:** Local cron/`HH:MM` scheduler (`schedule` + UI), 6-level `AGENTS.md` / `CRUSTAGENT.md` cascade, 4-tier `/` router, monotonic `System → Global → Workspace` hook cascade, and a 17-page VitePress documentation manual (`npm run docs:dev`).
