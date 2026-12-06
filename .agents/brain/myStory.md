# myStory.md — CrustAgent

## 2026-12-04 — Brainstorming & INTENT.md

I started with an empty workspace at `/config/Local-Storage/workspace-lucas/projects/Agents/CrustAgent`. I checked for `Cargo.toml`, `package.json`, and an existing `.agents/brain/myStory.md` via `view_file`—none existed yet. Note: my initial sandboxed `run_command` (`ls -la`) failed with `fork/exec .../language_server: operation not permitted`, which I'll need to watch when we move into scaffolding and toolchain checks.

Lucas and I aligned on the core shape of **CrustAgent**—a lean, local-first desktop harness reverse-engineered around the core Antigravity pair-programming loop rather than its long-tail feature set—and captured the decisions in `INTENT.md`:

- **Stack**: Tauri 2.0 desktop app with a Rust backend (owning agent loop, OpenRouter SSE client, tools, permission gate, SQLite, OS keyring) and React + TypeScript + Vite + Tailwind running inside Tauri's native OS WebView.
- **Permissions**:
  - Reads and writes inside the active workspace (and explicitly configured per-project allowed external directories) are auto-allowed in both Secure and Turbo modes.
  - Any access outside the workspace and allowed external directories—even reads—is always gated.
  - Terminal commands are gated in Secure mode (with injection-aware prefix auto-allow rules) and auto-allowed in Turbo mode, always subject to a hard safety floor against catastrophic commands and out-of-bounds escapes.
- **Brain & Story (`~/.crustagent/brain/`)**:
  - SQLite DB (`crustagent.db`), per-conversation artifacts, and a **two-tier** story/memory system: per-project working story (`projects/<project-id>/myStory.md`) + global promoted habits/preferences (`global/promoted.md`).
  - Core invariant lifecycle: Write -> Reflect -> Promote -> Forget (**hard delete** from active files + SQLite, since promotions preserve what matters).
- **Loop Support**: Built-in non-configurable turn/pre-compaction nudges + user-configurable custom nudges in Settings + token-aware context compaction.
- **OpenRouter + OWASP**: Hardcoded `X-OpenRouter-Title: CrustAgent` + `X-Title: CrustAgent` paired with hardcoded `HTTP-Referer: https://crustagent.app` (verified via OpenRouter docs that `HTTP-Referer` is required for app title attribution), backend-only API key stored in OS keyring (`keyring` crate), masked display only in UI, log/output redaction, sanitized Markdown rendering.
- **Scope Guardrails (v1)**: No MCP, no sub-agents, no browser automation. Git worktrees are supported.

## 2026-12-04 — Milestone `v0.0.0.1` Board & Foundational Docs

Lucas approved the `INTENT.md` artifact and Milestone `v0.0.0.1` Issue board (`MILESTONE_0.0.0.1.md`). I synced `INTENT.md` into the workspace root and authored the three foundational workspace documents:
- `README.md`: project overview, core capabilities, OWASP/OpenRouter summary, and `v0.0.0.1` non-goals.
- `ARCHITECTURE.md`: Tauri 2.0 + Rust module layout, `crustagent.db` ER schema, ReAct loop sequence diagram, path canonicalization & Git worktree boundary rules, injection-aware prefix matcher & Hard Safety Floor, two-tier Brain/Story lifecycle, compaction/nudges, and OWASP security table.
- `PROJECT.md`: living GitHub-style Milestone `v0.0.0.1` board tracking Issues #1–#13 with working conventions and acceptance criteria.

## 2026-12-04 — Deriving `PHILOSOPHY.md` from Shared History

Lucas asked for `PHILOSOPHY.md` written from an objective outside view of our actual development loop—deriving the epistemic shape from our real projects and conversations rather than enumerating rules. I walked backwards across `/config/.gemini/antigravity/brain/`, `user/USER.md`, `user/Opening-Premise.md`, `HermitCloud/.agents/brain/myStory.md`, `ShellGuard/.agents/brain/myStory.md`, and prior artifacts (`learning_proposal.md`, `walk_the_docs_stage_29a_audit.md`, `gateway-shellguard-territory-map.md`, `hermitcloud-mvp-19-rung-blueprint.md`).

From that evidence, I authored `PHILOSOPHY.md` around the recurring mechanics of our dyad: symbiotic collaborative friction as error correction, observable reality before abstraction, security as the skeleton (keep the wall, fix the storm), atomic bottom-up strokes with surgical file granularity and dual verification, plans aligning while code decides and stale scaffolding molts, and memory as a living metabolism (`Trail -> Reflect -> Promote -> Hard-Forget`) crystallized into CrustAgent's affordances. I then authored `QUICKSTART.md` covering Tauri 2.0 + OS keyring prerequisites, source build/dev commands, a 5-step first-boot walkthrough, `~/.crustagent/brain/` layout, and Linux troubleshooting, and linked both `PHILOSOPHY.md` and `QUICKSTART.md` in `README.md`.

## 2026-12-05 — Harness Model, UX Mockups, Host Reality Check & 19-Rung Blueprint

Created `HARNESS_MODEL.md` (synthesizing the seven interlocking subsystems and four nested operating loops) and `UX_MOCKUPS.md` (three Antigravity-inspired visual mockups covering the active 3-pane loop + Permission Gate, Brain/Story Inspector, and OWASP OpenRouter Settings modal).

Before walking the 19-rung causal ladder for `v0.0.0.1`, I checked the actual host toolchain directly:
- **Present:** `Ubuntu 26.04.1 LTS`, `rustc 1.97.0`, `cargo 1.97.0`, `node v22.23.0`, `npm 10.9.8`, `git 2.53.0`, `gcc`, `dpkg`, `apt-get`.
- **Missing on host right now:** `pkg-config`, `libwebkit2gtk-4.1-dev`, and `libsecret-1-dev` (no `libwebkit*` or `libsecret*` under `/usr/lib/x86_64-linux-gnu/`).

That physical observation shaped a cleaner Rust architecture inside `PLAN_19_RUNG_v0.0.0.1.md`: split the Rust backend into a pure-Rust, Tauri-free Cargo workspace crate (`crates/crustagent-core` using bundled `rusqlite` + `rustls`) plus a thin `src-tauri` desktop IPC shell. That lets the entire core engine compile and run `cargo test` headlessly without waiting on GTK/WebKit link time, while `src-tauri` links once the Linux Tauri system libs are installed.

## 2026-12-05 — 5-Pathway Subagent Trace & `TRAJECTORY.md`

Fanned out 5 parallel research subagents across all load-bearing invariable pathways (Security/OpenRouter, Boundary/Gate/Tools, ReAct Loop/Nudges/Compaction, Two-Tier Brain/SQLite, and Tauri 2.0 UI/IPC/Rendering) and synthesized every finding and reconciliation into `TRAJECTORY.md` (linked in `README.md`).

Eleven critical traps (`T1`–`T11`) were caught and resolved on paper before line 1 of code—most notably: Tauri 2.0 WebKitGTK CSP requiring `ipc:`/`ipc.localhost` (`T1`), dangling-symlink escapes requiring an iterative component-walker (`T2`), `.git/hooks` write-to-RCE in Secure mode (`T3`), single-`&`/`${`/Bidi prefix bypasses (`T4`), two-track `reasoning` + `reasoning_details` round-tripping (`T5`), pure-Rust `keyring` (`sync-secret-service` + `crypto-rust`) eliminating `libsecret-1-dev`/`libssl-dev` (`T7`), 1:1 `tool_call_id` synthetic closure (`T8`), `brain_file_state.dirty` preventing hard-delete crash resurrection (`T10`), and Mermaid `htmlLabels: false` + `DOMPurify` + `rehype-highlight` eliminating WebKitGTK blank-text/XSS/Wasm-CSP conflicts (`T11`). Also reconciled all 5 pathways' SQLite columns into Migration `001_initial` upfront.

## 2026-12-05 — Full `v0.0.0.1` Scaffold & Verification (Issues `#1`–`#12` Done)

Installed Ubuntu Tauri 2.0 native system libs (`pkg-config`, `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`), initialized Git (`main`), and built the complete CrustAgent `v0.0.0.1` codebase bottom-up:

- **`crates/crustagent-core` (pure-Rust engine):**
  - `security/{redactor,keyring,boundary}.rs`: panic-safe `try_read()` redactor + tracing/panic boot hooks; `ApiKey(Zeroizing)` + pure-Rust `keyring` v3 (`sync-secret-service` + `crypto-rust`, `spawn_blocking` + 10s timeout); iterative component-walking canonicalizer (`lstat` + `read_link` + 40-hop `ELOOP` guard), Git worktree vs submodule (`commondir`) detection, and `.git/**` internal protection.
  - `brain/{mod,db,types,repo,repo_chat,repo_brain,story,story_markdown}.rs`: `~/.crustagent/brain/` `0700`/`0600` bootstrap, reconciled Migration `001_initial`, `PRAGMA foreign_keys = ON` + `secure_delete = ON` + WAL + `recover_interrupted_runs()`, `BrainLockRegistry`, `brain_file_state.dirty` crash-resurrection guard + external-edit SHA-256 reconciler, short `st_`/`pr_` IDs, hard delete, and token-budgeted `open`-first cold-start packing.
  - `openrouter/{mod,models,sse}.rs`: TLS 1.2+ `rustls` pinned to `https://openrouter.ai/api/v1` with non-origin redirect blocking, per-request sensitive `Authorization: Bearer`, hardcoded `X-OpenRouter-Title: CrustAgent` / `X-Title: CrustAgent` / `HTTP-Referer: https://crustagent.app`, sans-I/O byte-line `SseParser` with two-track reasoning + `reasoning_details` preservation and HTTP 200 mid-stream error detection.
  - `gate/{mod,policy,prefix,safety_floor}.rs`: 3-stage pipeline (`SafetyFloor -> Policy -> Prefix -> Async Coordinator`), `.git/**` write gating, POSIX-subset injection lexer rejecting `&`, `&&`, `||`, `;`, `|`, `$(`, backticks, `${`, redirects, control chars, and Bidi overrides, plus insert-before-emit + RAII cleanup + server-side prefix validation.
  - `tools/{mod,schemas,fs_read,fs_write,terminal,artifacts,brain_tools}.rs`: all 13 tools wired through `Validate -> Boundary -> Gate -> Execute(Cancel) -> Redact`, including `O_NOFOLLOW` binary-safe `view_file`, `ignore`-backed search, CRLF-preserving atomic `replace_file_content`, `setpgid` + scrubbed-env + head/tail-truncated `run_command` with `-pgid` kill before `wait()`, strict artifact filename validation, and Brain lifecycle tools.
  - `loop_engine/{mod,context,tool_batch,nudges,compaction}.rs`: KV-cache-friendly context assembly, single-flight ReAct loop with 1:1 `tool_call_id` synthetic closure on Deny/Cancel, delta-triggered persisted nudges, and 3-phase compaction (ephemeral Brain-only Story Flush + atomic-unit tail cut + rolling checkpoint).
- **`src-tauri/` (thin Tauri 2.0 shell):** least-privilege `capabilities/default.json` (`dialog:allow-open` only), prod `ipc:` CSP + Vite `devCsp`, 25ms delta-coalescing `TauriChannelSink`, 32 typed IPC commands, and `RunEvent::Exit` `CancellationToken` + WAL truncate cleanup.
- **`src/` (React 19 + TypeScript + Tailwind v4):** 4 focused Zustand stores, `requestAnimationFrame` `StreamDeltaBuffer`, sanitized `<MarkdownView />` (`rehype-highlight` + `MermaidBlock` with `securityLevel: 'strict'`, `htmlLabels: false`, `DOMPurify` forbidding `<foreignObject>`), Left Sidebar, Center Pane with onboarding/thinking/tool pills/inline Permission Gate/ephemeral nudge banner/context meter, Right Panel (`Artifacts` | `Brain` with Promote & 2-click Hard-Forget), and 4-tab Settings Modal.

### Verified & Audited
- `wc -l` audit caught 3 Rust files exceeding 500 lines (`loop_engine/mod.rs`, `brain/story.rs`, `brain/repo.rs`); immediately split out `tool_batch.rs`, `story_markdown.rs`, `repo_chat.rs`, and `tests/integration_core.rs` so **100% of files across `src/`, `crates/`, and `src-tauri/` sit at or below 478 lines**.
- `npm run build` (`tsc --noEmit && vite build`): **0 errors**.
- `cargo check --workspace` (including `src-tauri` WebKitGTK/GTK3): **0 errors, 0 warnings**.
- `cargo test --workspace`: **all core unit & integration tests passing**.
- Synced `SECURITY.md`, `ARCHITECTURE.md`, `QUICKSTART.md`, and `PROJECT.md` to bow to shipped code.

### Open / Remaining for Issue `#13` (Dual-Testing Gate)
- Automated gates are 100% green; what I cannot verify headlessly is live desktop window visual feel, real D-Bus Secret Service unlock on Lucas's desktop session, live OpenRouter streaming attribution in his dashboard, and real `npm run tauri dev` interaction—Lucas's live pass is the final oracle to close Issue `#13` and tag `v0.0.0.1`.

## 2026-12-06 — Unified Model Lists & Selection Persistence

Lucas caught a real UX bug in `v0.0.0.1`: the composer/landing model dropdown and the Settings OpenRouter model list showed different subsets of models, and model selection did not persist/sync consistently between them.

Tracing the state flow showed three seams causing the split:
1. `OpenRouterTab.tsx` sliced `filteredModels` to `.slice(0, 80)` while `ComposerDock.tsx` sliced `models.slice(0, 120)`.
2. `OpenRouterTab.tsx` only called `updateSettings({ default_model_id })`, leaving an active conversation's `model_id` pointing at the previous model.
3. `CenterPane.tsx`'s `handleSelectModel` called `ipc.updateConversationModel` without updating `useChatStreamStore`'s in-memory `detailsByConv[activeConversationId].conversation`, and `selectedModelId` checked `detail?.conversation.model_id ?? settings.default_model_id`, so stale conversation state shadowed Settings changes.

Changes landed:
- Added `updateConversationRecord` to `src/state/useChatStreamStore.ts` to keep `detailsByConv[conv.id].conversation` in sync with SQLite.
- Added unified `selectModel(modelId, activeConversationId)` to `src/state/useSettingsStore.ts` that persists `default_model_id` via `ipc.updateSettings` and, when a conversation is active, updates SQLite via `ipc.updateConversationModel` and patches `useChatStreamStore`.
- Removed `.slice(0, 80)` in `src/components/settings/OpenRouterTab.tsx` and `.slice(0, 120)` in `src/components/chat/ComposerDock.tsx` (plus a fallback `<option>` if `selectedModelId` is not yet in `models`), and wired both `OpenRouterTab.tsx` and `CenterPane.tsx` to `selectModel`.
- Verified `npm run build` (`tsc --noEmit && vite build`) passes with exit code 0.

## 2026-12-06 — Encrypted Fallback Vault for Webtop / proot Environments

Lucas runs CrustAgent inside a webtop environment (with plans for a `proot` version) where no OS Secret Service / D-Bus keyring daemon exists. Rather than lowering the bar to plaintext config files, we added a pure-Rust encrypted fallback vault supporting both **Passphrase-Locked** and **Auto-Unlocked** modes, selectable in Settings when no OS keyring is detected (or forced via `CRUSTAGENT_FORCE_VAULT=1`).

Changes landed:
- **`crates/crustagent-core/Cargo.toml`**: added pure-Rust `aes-gcm`, `argon2`, `base64`, and `getrandom` (falls back to `/dev/urandom` on older Android/proot kernels).
- **`crates/crustagent-core/src/security/{vault_crypto,vault,hybrid_store,keyring}.rs`**:
  - `vault_crypto.rs`: AES-256-GCM with AAD mode binding (`crustagent:vault:v1:<mode>`), OWASP Argon2id (`m=64 MiB, t=3, p=1`), domain-separated local master-key KDF, symlink-rejecting atomic `0600` writes, and zero-overwrite file wipe on delete/mode switch.
  - `vault.rs`: `EncryptedVaultStore` storing `~/.crustagent/vault.enc` (`0600`, sibling outside `brain/`), optional `~/.crustagent/.vault.key` (`0600`, only for `auto_local` and wiped immediately when switching to `passphrase` or deleting), `spawn_blocking` Argon2id unlock, `lock()` RAM wipe, and `CoreError::VaultLocked`.
  - `hybrid_store.rs`: `HybridSecretStore` probing the OS keyring once (3s timeout, cached via `OnceCell`), using native OS keyring when available and seamlessly falling back to `EncryptedVaultStore` when absent (also honoring migrated `vault.enc` files).
- **`crates/crustagent-core/src/gate/safety_floor.rs`**: added `"vault.enc"` and `".vault.key"` to Hard Safety Floor secret-probe needles.
- **`src-tauri/src/ipc/{mod,settings_cmds}.rs` & `lib.rs`**: switched `AppState::bootstrap` to `HybridSecretStore` and exposed one-way IPC commands `set_api_key_vault`, `unlock_vault`, and `lock_vault`.
- **`src/`**: extended `ApiKeyStatus` (`locked`, `os_keyring_available`, vault backend kinds), added Settings dual-mode vault setup/lock/unlock UI in `OpenRouterTab.tsx` (extracting `ModelCatalogSection.tsx`), and replaced the old keyring-unavailable dead-end in `CenterPane.tsx` with an inline passphrase unlock card + encrypted-vault onboarding card.
- Updated `SECURITY.md` Section 2B honestly with both modes and their threat boundaries.

### Verification
- `cargo test --workspace`: **32/32 passed** (29 unit tests including passphrase lock/unlock/wrong-passphrase, auto-local cold-restart + keyfile wipe on switch, and cold-read ciphertext tamper rejection + 3 integration tests).
- `cargo check --workspace` (including `src-tauri`): **0 errors, 0 warnings**.
- `npm run build` (`tsc --noEmit && vite build`): **0 errors** (`✓ built in 2m 39s`).

## 2026-12-06 — Web Fetch, Zero-Key Web Search & Default-Gated URL Permissions (`feat/web-fetch-permissions`)

Committed the clean `v0.0.0.1` baseline onto `main` (`b2e183f`) and cut `feat/web-fetch-permissions`. Mapped the surface in `WEB_FETCH_SURFACE_MAP.md` and aligned with Lucas on: both `web_fetch(url)` and zero-key `web_search(query)` routed through the same URL gate, strict `https://` only at the Hard Network Safety Floor, and pure-Rust `html2text` conversion.

Changes landed:
- **`crates/crustagent-core/src/security/web_policy.rs`**: strict `https://`-only parser, punycode/lowercase host normalization, embedded-credential rejection, IPv4/IPv6/mapped-IPv6 anti-SSRF classifier + `resolve_and_verify_public_addrs` DNS pinning helper, canonical pattern normalizer (`docs.rs`, `*.github.com`, `github.com/rust-lang/`, rejecting `*` and `*.com`), and Deny-wins-over-Allow matcher.
- **`crates/crustagent-core/src/brain/{db,repo}.rs`**: forward-only Migration `002_web_permissions` adding `web_permission_rules` (`workspace_id NULL` for global rules, `UNIQUE(scope_key, pattern)` upsert semantics) and CRUD methods.
- **`crates/crustagent-core/src/gate/{policy,mod}.rs`, `events.rs`, `loop_engine/tool_batch.rs`**: added `GateReason::WebFetch`, `decide_web_fetch`, `GateDecision::AlwaysAllowSite` / `AlwaysDenySite` with server-side host re-validation, and moved permission-rule loading *inside* the per-tool-call loop in `tool_batch.rs` so clicking "Always Allow `<host>`" on call #1 immediately applies to call #2 in the same turn.
- **`crates/crustagent-core/src/tools/{web_fetch,schemas,mod}.rs` & `loop_engine/context.rs`**: added isolated `reqwest` HTTPS fetcher (zero OpenRouter credentials/cookies, DNS-pinned `resolve_to_addrs`, manual hop-by-hop redirect checks up to 5 hops refusing silent cross-host redirects to unlisted sites, 2 MiB streaming cap, `html2text` extraction capped at 24 KiB, `Redactor` pass, and untrusted-data envelope) plus zero-key DuckDuckGo HTML `web_search` parser. Note: `tools/mod.rs` grew to 555 lines and is a good candidate for splitting `resolve_verdict` out on the next touch.
- **`src-tauri/` & `src/`**: exposed `list_web_rules`, `add_web_rule`, `delete_web_rule` IPC commands; extended `PermissionGateCard.tsx` with **Always Allow `<host>`** and **Always Deny `<host>`** buttons; added `WebPermissionsSection.tsx` inside Settings → Permissions & Safety; updated `SECURITY.md`.

### Verification
- `cargo test --workspace`: **39/39 passed** (35 unit tests covering strict HTTPS/SSRF blocking, wildcard validation, Deny-beats-Allow, `html2text` script stripping, DuckDuckGo `uddg` unwrapping + 4 integration tests including Migration 002 default gate, `AlwaysDenySite` persistence, server-side host validation, and upsert precedence).
- `cargo check --workspace` (including `src-tauri`): **0 errors, 0 warnings**.
- `npm run build` (`tsc --noEmit && vite build`): **0 errors** (`✓ built in 2m 31s`).



