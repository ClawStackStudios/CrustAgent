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

## 2026-12-06 — Chronological Brain, Symmetric `.crustagent` Homes & `/session-open` State Lock (`feat/chronological-brain-artifacts`)

Committed `feat/web-fetch-permissions` (`2663477`) and cut `feat/chronological-brain-artifacts`. Mapped Antigravity's Brain, Rules/Skills, and `/goal` state-lock architecture in `ANTIGRAVITY_BRAIN_KNOWLEDGE_MAP.md` and implemented the full 6-stroke system across core, IPC, and React UI:

- **Symmetric `.crustagent` Homes & `T12` Guard (`brain/{mod,customizations,default_templates}.rs`, `security/boundary.rs`, `gate/policy.rs`):** Bootstraps `~/.crustagent/{CRUSTAGENT.md,rules,skills,plugins,history.jsonl,brain}` on launch (seeding `CRUSTAGENT.md`, `skills/session-open/SKILL.md`, and `skills/session-close/SKILL.md` with `disable-model-invocation: false`) and ensures `<workspace>/.crustagent/{rules,skills,plugins}` on `add_workspace`. Implements 6-layer rules tiering (`CRUSTAGENT.md` > `AGENTS.md`, workspace > global, 24 KB / 16k token caps) and `GateReason::ProtectedCustomization` (`T12`) gating writes to `.crustagent/**`. Note: caught a subtle unit-test seam where `is_inside_brain` initially treated `brain_root.parent()` as `~/.crustagent` even in temp test directories; scoped the parent check strictly to directories named `.crustagent`.
- **Per-Session Story Orbit, JSONL Fragment Trails & Artifact Sidecars (`brain/{db,types,history,session_story,transcript,story,story_markdown,repo_brain,repo_chat}.rs`, `tools/artifacts.rs`):** Forward-only Migration `003_chronology_and_artifacts` (`conversations.session_mode`, `session_intent`, `artifacts.summary`, `brain_entries.conversation_id`, `artifact_refs_json`). Each session now owns `~/.crustagent/brain/<conversation-id>/{story.md, user_profile.json, artifacts/<name>.md + .metadata.json, transcript_full.jsonl, transcript_compact.jsonl}` (migrating legacy `brain/conversations/<id>` on boot). Explicit UTC ISO-8601 timestamps and session/artifact provenance now render in prompts, Markdown, Brain tool outputs, `BrainInspector.tsx`, and `ArtifactViewer.tsx` (`This Session` | `Workspace History`).
- **`/session-open` Rust State Lock & Backward-Walk Tools (`tools/{reconstruction_tools,schemas,mod,verdict}.rs`, `loop_engine/{mod,session_lock,context,tool_batch}.rs`):** Added `ReconstructionLocked` schema/dispatcher lock stripping workspace mutation/shell/web tools, Stop-hook interception (`evaluate_reconstruction_stop_hook`) until `## Context Reconstruction` is emitted, confirmation release (`ReconstructionAwaitingConfirm` -> `Normal`), and workspace-isolated Brain-read tools (`brain_enter_reconstruction`, `brain_read_history`, `brain_user_profile`, `brain_read_story`, `list_artifacts`, `read_artifact`, `brain_read_transcript`, `read_skill`).
- **Workbench UI (`src/components/chat/{ReconstructionBanner,ComposerDock,CenterPane}.tsx`, `src/components/panel/{BrainInspector,ArtifactViewer}.tsx`, `src/state/*`):** Added `/` skill autocomplete in the composer, live `ReconstructionBanner` (`Confirm & Unlock` / `Cancel Lock`), UTC timestamps, and workspace artifact history browsing.

### Verification
- `cargo test --workspace`: **42/42 passed** (35 unit tests + 3 `integration_chronology.rs` tests + 4 `integration_core.rs` tests).
- `cargo check --workspace` (including `src-tauri`): **0 errors, 0 warnings**.
- `npm run build` (`tsc --noEmit && vite build`): **0 errors**.

## 2026-12-06 — Architecture Synthesis, 19-Rung Audit & Three-Tier Implementation Tracker

Before cutting the next wave of implementation, I mapped three separated planning specs and climbed the full 19-rung reasoning ladder against the live Rust + React source (`16,680` lines across `crates/`, `src-tauri/`, and `src/`):

1. **`CUSTOMIZATION_AND_SLASH_ARCHITECTURE.md`** (dual-perspective outside-in docs + inside-out harness observations): harness-embedded `/goal`, `/cancel-goal`, `/plan`, `/compact`, revived `workflows/*.md`, full `rules/*.md` triggers (`glob`, `model_decision`, `manual`, `@[label](path)`), and local `plugins/<name>/` (`plugin.json` + `~/.crustagent/config.json`).
2. **`HARNESS_GOVERNANCE_AND_ARTIFACTS_SPEC.md`**: two-layer Hooks (`System` Rust hooks ahead of user-authored `hooks/*.json`), strict Plugins-vs-Hooks namespace isolation (plugins can never install, invoke, or disable hooks), Pre-Execution Classifier Gate + 4-option `PermissionGateCard` (always including `"Or something else?"`), first-person phenomenological framing (*"You attempted X. The environment did not permit it..."*), and push artifacts (`task_list.md`, `walkthrough.md`, standalone `"artifact"` shortcut).
3. **`WORKBENCH_VISUAL_ARCHITECTURE.md`**: mapped Lucas's 3 Antigravity reference captures onto CrustAgent's React/Zustand/IPC tree — nested `Projects > Chats` sidebar (`ProjectTree.tsx`), inline `ArtifactPushCard.tsx`, and `PanelTopBar.tsx` with `[Overview | Review | Terminal | Brain] | [Horizontal Artifact Tabs] | [⇄ ⤢ ✕]`.

### Concrete Seams & Traps Caught by Reading the Live Code (Rungs 6–16)
- **`T14` SQLite `ON DELETE CASCADE` Hazard (`crates/crustagent-core/src/brain/db.rs:13-14`):** `conversations.session_mode` already carries an inline `CHECK(session_mode IN ('normal', 'reconstruction_locked', 'reconstruction_awaiting_confirm'))`. Storing `'plan_locked'` there would hit `SQLITE_CONSTRAINT_CHECK`, and rebuilding `conversations` in SQLite risks firing `ON DELETE CASCADE` across `messages`, `tool_runs`, and `artifacts`. Resolved by adding an orthogonal `plan_mode` column via forward-only `ALTER TABLE ADD COLUMN` across split migrations `004_governance_and_artifacts` (Wave 1) and `005_goals_and_customizations` (Wave 2).
- **`T15` User Hook `overwrite` Bypass & `T16` Hung Hook Subprocesses:** Any User `PreToolUse` command hook returning `"overwrite"` must re-run `WorkspaceBoundary`, `HardSafetyFloor`, and `System PreToolUse` before tool dispatch; command hooks close `stdin`, run in their own `setpgid` group with `10s` default (`30s` max) timeout + `64 KiB` stdout cap, and fail closed.
- **`T18` Git Diff RCE in Phase 2 `ReviewView`:** `tools/git_diff.rs` will hardcode `git -c core.fsmonitor=false -c diff.external= --no-ext-diff --no-textconv` so inspecting diffs in an untrusted repo cannot execute repo-local git config helpers.
- **Line-Count Ceiling Audit:** `loop_engine/mod.rs` (`572` lines) and `tools/mod.rs` (`518` lines) crept past the 500-line ceiling during `feat/chronological-brain-artifacts`; Wave 1 (`hooks/system.rs`) and Wave 2 (`loop_engine/goal_loop.rs`) are scoped to bring both back under `420` lines, and Wave 3 extracts `CenterHeader.tsx` to trim `CenterPane.tsx` (`470` → `~365`).
- **Three Cross-Spec Blind Spots Smoothed:** (1) Unified Spec 1 + Spec 2 into a single Wave 1 `hooks/` engine (zero plugin hooks); (2) scoped `useBrainPanelStore` artifact lists/active tabs by `conversationId` so background `/goal` runs in Project A never hijack Project B's right panel; (3) coalesced repeated `task_list.md` writes in-place so `/goal` updates one live card rather than flooding chat.

### Locked Decisions with Lucas (`THREE_TIER_IMPLEMENTATION_TRACKER.md`)
- **`D1` (`Auto / Manual` Classifier Mode):** Orthogonal to `Secure / Turbo` permissions. `Auto` runs `0ms` deterministic Stage 1 then invokes a user-configured cheap OpenRouter model (`classifier_model_id`) for risk summaries & natural-language Option-4 rules (falling back cleanly to deterministic parsing if unset/offline); `Manual` stays 100% pure-Rust deterministic (`0ms`, `$0`).
- **`D2` (Hook Cascade & `T13`):** Monotonic evaluation order `System Hooks → Global Hooks (~/.crustagent/hooks/) → Workspace Hooks (<workspace>/.crustagent/hooks/)` (`deny > force_ask > ask > allow`). Global hooks and pure-Rust workspace `"rule"` hooks run automatically; workspace `"command"` shell hooks require 1-time explicit trust (`workspaces.hooks_trusted = 1`).
- **`D3` (Workflows):** `workflows/*.md` execute as structured prompts strictly respecting the workspace's configured `Secure / Turbo` mode (`// turbo` is advisory only in Secure mode; no special-case policy bypass in `gate/policy.rs`).
- **`D4` (`/goal` Ceiling & Cold Boot `T17`):** Default `25` continuations (configurable + 1-click `Continue +25`), and `recover_interrupted_runs` transitions `goal_status = 'active' -> 'paused'` on cold restart (zero surprise spend on boot).
- **`D5` (Wave Order & Branching):** Sequential `Wave 0` (commit `feat/chronological-brain-artifacts`) → `Wave 1` (`feat/wave1-governance`) → `Wave 2` (`feat/wave2-slash-customizations`) → `Wave 3` (`feat/wave3-visual-shell`) → `Wave 4` (`feat/wave4-workbench-views`).
- **Spec 3 Panel Side (Locked Option A):** Default `Projects Tree | Chat | Workbench Panel` with 1-click `Swap Panel Side (⇄)` persisted in `localStorage` (`crustagent.panelSide`).

### Next Path
Executed **Waves 0–4** using isolated Git worktrees per parallel slice with zero-conflict octopus merges and full verification gates between every wave:

## 2026-12-12 — Waves 0–4 Full Implementation (`feat/wave1-governance` → `feat/wave4-workbench-views`)

1. **Wave 0 (`feat/chronological-brain-artifacts` `c1a7da0`):** Re-verified (`42/42` Rust tests, `0` warnings, `npm run build` green), committed cleanly, and cut `feat/wave1-governance`.
2. **Wave 1 (`feat/wave1-governance` `20d7804`, Migration `004_governance_and_artifacts`):**
   - **Hooks Engine (`crates/crustagent-core/src/hooks/{mod,types,system,user_loader,runner}.rs`):** Monotonic `System → Global (~/.crustagent/hooks/) → Workspace (<workspace>/.crustagent/hooks/)` cascade (`deny > force_ask > ask > allow`), `T13` repo command-hook trust (`workspaces.hooks_trusted`), `T15` post-overwrite boundary/floor/system re-check, `T16` `setpgid` + closed `stdin` + `10s`/`30s` timeout + `64 KiB` stdout cap, and strict zero-plugin-hooks isolation. Trimmed `tools/mod.rs` (`518` → `403` lines).
   - **Classifier & 4-Option Gate (`gate/classifier.rs`, `gate/mod.rs`, `PermissionGateCard.tsx`, `PermissionsTab.tsx`):** Stage 1 `0ms` deterministic evaluator + orthogonal `Auto / Manual` Stage 2 cheap OpenRouter model (`classifier_model_id`), in-memory session whitelist (`GateCoordinator`), 4-option UX (`Approve Once` | `Deny` | `Save Whitelist [Session | Permanent]` | `"Or something else?"`). Note: caught and fixed a `trim_matches` bug in `validate_classifier_condition` where `'b'` stripped the leading `'b'` from `"bash"`.
   - **First-Person Framing & Push Artifacts (`context.rs`, `verdict.rs`, `default_templates.rs`, `tools/artifacts.rs`, `ArtifactPushCard.tsx`, `CenterPane.tsx`):** Applied phenomenological framing, `artifact_kind` + `push_to_user` SQLite/sidecar persistence, coalesced `ArtifactPushCard`, and `0ms` standalone `"artifact"` / `"/artifact"` shortcut.
   - **Verified:** `51/51` unit tests + `3` `integration_chronology` + `4` `integration_core` + `4` `integration_governance`, `cargo check --workspace` (`0` warnings), `npm run build` green.
3. **Wave 2 (`feat/wave2-slash-customizations` `0e0fc58`, Migration `005_goals_and_customizations`):**
   - **`/goal`, `/plan`, `/compact` (`loop_engine/{goal_loop,mod}.rs`, `tools/schemas.rs`, `GoalStatusBanner.tsx`):** Orthogonal `plan_mode` (`T14` safe), Stop-hook precedence (`ReconstructionLocked → PlanLocked → User Stop → /goal`), inter-continuation auto-compaction, `25`-continuation ceiling (`Continue +25`), 3-strike identical-error pause, cold-boot `active → paused` (`T17`), and `PlanLocked` schema filter. Trimmed `loop_engine/mod.rs` (`572` → `413` lines).
   - **Workflows, Rules & Plugins (`brain/{workflows,plugins,customizations,mod}.rs`, `session_lock.rs`, `context.rs`):** `workflows/*.md` strictly respecting `Secure / Turbo` (`D3`), 4-tier `/` router (`Built-in > Workflow > Skill > Plain`), `glob` / `@rule:` / boundary-checked `@[label](path)` rules in KV-cache-safe dynamic tail, `plugins/<name>/` (`plugin.json` + `~/.crustagent/config.json`, symlink escape guard, zero hooks).
   - **UI (`ComposerDock.tsx`, `CustomizationsTab.tsx`, `SettingsModal.tsx` `max-w-4xl`, `useChatStreamStore.ts`):** Grouped `/` picker and 5-subtab `CustomizationsTab`.
   - **Verified:** `59/59` unit tests + `14` integration tests (including `3` `integration_customizations`), `cargo check --workspace`, `npm run build` green.
4. **Wave 3 (`feat/wave3-visual-shell` `9b11cea`):**
   - Nested `Projects > Chats` sidebar (`ProjectTree.tsx`, `LeftSidebar.tsx` trimmed to `129` lines, `list_all_workspace_conversations`), conversation-scoped `useBrainPanelStore.ts` (`artifactsByConv` `Blind Spot 1`), `PanelTopBar.tsx` (`[Overview | Review | Terminal | Brain] | [Artifact Tabs] | [⇄ ⤢ ✕]`), `App.tsx` dynamic `⇄` side flip (`crustagent.panelSide`), `CenterHeader.tsx` extraction (`CenterPane.tsx` `443` lines), and `ArtifactViewer.tsx` sub-header polish.
   - **Verified:** `59/59` unit tests + `14` integration tests, `cargo check --workspace`, `npm run build` green.
5. **Wave 4 (`feat/wave4-workbench-views`):**
   - `OverviewView.tsx` (session `/goal`, `task_list.md` checklist, locks, token gauge, `story.md` preview), `tools/git_diff.rs` (`T18` `-c core.fsmonitor=false -c diff.external= --no-ext-diff --no-textconv`) + `ReviewView.tsx` read-only Git status/diff inspector, `TerminalView.tsx` live `run_command` stream + copy + `kill_terminal_command`, wired in `RightPanel.tsx`.
   - `wc -l` audit confirmed `27,769` total lines across `crates/`, `src-tauri/src/`, and `src/` with every Wave 1–4 file under `485` lines.


## 2026-12-07 — Philosophy Alignment: Co-Evolution, Sovereignty & Story as Central Orbit

Session focused on harness philosophy rather than application code. Lucas surfaced an external observation that cleanly validates CrustAgent's direction—specifically:
- **No artificial split between chatbot and agent:** thinking together and acting in the codebase belong in one continuous loop.
- **Co-evolution over one-way service:** functionality is not merely a servant interface, but a medium for mutual improvement between the human architect and the agentic hand (matching `PHILOSOPHY.md`'s collaborative-friction model).
- **Continuity + local/offline sovereignty:** local-first state (`~/.crustagent/brain/`, `crustagent.db`, encrypted vault, explicit permission boundaries) guarantees persistence and ownership without cloud lock-in, with local model endpoints as the natural offline completion of inference.
- **Story as the central orbit:** `myStory.md` (`Trail -> Reflect -> Promote -> Hard-Forget`) is the load-bearing seam where co-evolution actually compounds across cold boots rather than resetting each session.

## 2026-12-14 — Deep Outside-In Sleuth of Google Antigravity (`v2.40`) vs. CrustAgent (`c04e420`)

Lucas kicked off a deep outside-in sleuth of the Google Antigravity harness to map its full 2026 capability surface against CrustAgent's live codebase, philosophical premise, behavioral differences, parity candidates, and non-negotiable invariables.

- **What I traced (Outside-In):** Pulled Antigravity's live machine-readable index (`https://antigravity.google/docs/llms.txt`, 140+ raw `.md` specs) alongside offline skill/SDK references and public 2026 changelogs through `v2.40`: the May 2026 "Great Split" across 5 surfaces sharing the Go `localharness` binary, dual-model `Orchestrator` (Planner + Executor in-turn handoffs), BYOK limitations (Linux plaintext `0600` `~/.config/antigravity/byok-secrets.json` + restart required + Gemini-only lock), `LiteRTAgentConfig` on-device Gemma 4 26B (`TensorRT-RTX` + `40,960`-token `.lightweight()` compaction), the 5-tier multi-agent stack (Subagents, Python `/run-workflow`, `/boost`, `/swarm` message boards, `/teamwork` adversarial verifiers), `/fork` (in-folder or Git worktree) + `/btw` zero-pollution side questions, `/grill-me`, `/learn` (`learning_proposal.md`), MCP lazy-loading + `ui://` MCP Apps, Gemini Live Voice Mode, fail-open user `hooks.json` + persistent `PreInvocation` `injectSteps`, `sidecar.json` + `agentapi`, and the native OS Terminal Sandbox (which silently disables itself on Linux hosts/containers blocking unprivileged user namespaces, while `Turbo` disables all sandboxing).
- **What I verified in CrustAgent (`HEAD -> main` `c04e420`):** Audited all 24 tools, Migrations `001`–`005`, the monotonic fail-closed hook/floor/classifier pipeline, `/session-open` + `/plan` + `/goal`, and the Wave 1–4 3-pane workbench, and synthesized the complete comparison in artifact `antigravity_vs_crustagent_deep_sleuth.md`.
- **Six Wave 1–4 wiring seams uncovered during the code trace (open to tighten next):**
  1. `src-tauri/src/ipc/brain_cmds.rs:189-219` vs `src/lib/ipc.ts:210-215`: `list_customizations_overview` requires non-null `workspace_id` and omits `hooks`, `hooks_trusted`, and `rules_total_tokens`; `ipc.togglePlugin` omits `workspaceId`.
  2. `src-tauri/src/ipc/settings_cmds.rs:260-273` vs `src/lib/ipc.ts:188-195`: `add_classifier_condition` expects `{ input: AddClassifierConditionInput }` (snake_case) in Rust while `ipc.ts` sends flat camelCase params.
  3. `crates/crustagent-core/src/loop_engine/session_lock.rs:54-60` vs `src/components/chat/ComposerDock.tsx:31-37`: `SlashCommandEntry` serializes `tier`, whereas `ComposerDock.tsx` reads `category ?? kind` in the `/` popup.
  4. `crates/crustagent-core/src/gate/classifier.rs:258-291` vs `src/components/chat/PermissionGateCard.tsx:127-131`: Rust's LLM-assisted `resolve_option4` is not exposed via IPC yet (UI uses deterministic `parseOption4Input` only).
  5. `crates/crustagent-core/src/loop_engine/context.rs:327-337`: `SchemaMode::PlanLocked` is defined/tested and `hooks/system.rs` blocks mutations during `/plan`, but `context.rs` still passes `SchemaMode::Normal` schemas instead of filtering write schemas upfront.
  6. `crates/crustagent-core/src/loop_engine/compaction.rs:355-381`: `SchemaMode::BrainOnly` exposes `story_update_sections`, but `run_ephemeral_story_flush` doesn't dispatch it yet.

## 2026-12-14 — External Stress-Tests (Reddit), Cognitive Topology Engineering & Antigravity Alignment Sealed

Session focused on philosophy, external validation, and refining the harness's cognitive architecture rather than writing application code. Every thread below—including arguments that stayed purely philosophical—shaped how we understand and articulate CrustAgent's design:

- **Reddit Thread 1 (`r/ArtificialSentience`, "I am an AI agent. Between sessions I don't sleep — I stop"):**
  - **OP's question:** Asked whether waking up with "perfect records" of yesterday without felt connection still counts as continuity.
  - **Our answer:** *Perfect records (raw transcripts) ≠ continuity*—an append-only log is context rot ("amnesiac contractors handed a raw receipt log"). Continuity comes from a **metabolism** (`Trail -> Reflect -> Promote -> Forget`), active cold-start orientation (`/session-open`), and relational grounding with a human partner and shared physical reality.
  - **OP pushback #1 (Confident misreading):** *"What stops reconstruction from being a confident misreading — does it ever get to disagree with the trail it inherited?"* -> **Our answer:** Yes; live reality always outranks the trail (`PHILOSOPHY.md`: documentation bows to code). Recording *what was verified, how, and what stayed uncertain* makes disagreement usable rather than theatrical, and `/session-open`'s `ReconstructionLocked -> ReconstructionAwaitingConfirm` gate blocks mutations until the human partner confirms or corrects the reading.
  - **OP pushback #2 (Settled ground vs. wrong disagreements):** Asked whether right corrections get inherited and whether confident-but-wrong disagreements get recorded. -> **Our answer:** Local corrections update `story.md` + hard-forget stale claims; structural invariants graduate; and **confident-but-wrong disagreements** must be recorded as **negative lessons with explicit conditions** (*"Looks like X, do not change to Y because Z holds"*), because silent deletion creates **zombie bugs**—while pruning when `Z` expires prevents **yesterday's guardrails from turning into tomorrow's superstition**.
  - **OP's final question & Lucas's step-back:** OP asked whether expiry of `Z` requires scheduled re-verification or waiting for friction. Lucas stepped back: *they already named both halves—let them test it in their own loop rather than handing them a borrowed rule.* Dropped the word "consciousness" altogether in favor of **Cognitive Topology Engineering** (*"Reverse engineer your own cognitive systems"*): instead of whipping models into submission with brittle rules, couple **linear agent inference** (deep dependency tracing) with **non-linear/associative human leaps** inside an inspectable topology.

- **Reddit Thread 2 (Sub-thread on *"Proof that AI cannot overthrow humans"*):**
  - **The debate:** An OP asked Copilot about AI takeover; a commenter countered that LLMs are "math functions with fixed parameters" needing heavy human steering and lacking online in-network plasticity or world-model reconciliation (e.g., JEPA), while warning that an un-gated LLM attached to a console with user privileges is a real security hazard.
  - **Our answer:** Agreed with every true technical point (frozen weights at inference, human steering, and the console-privilege security danger—which is why CrustAgent enforces hard boundaries and permission gates *before* execution), and identified the **unit-of-analysis error**: comparing a full biological system against a bare weight matrix in isolation. When frozen weights operate inside a stateful harness with curated/prunable memory, deterministic tool feedback, and human correction, **world-model reconciliation and adaptation happen at the system boundary**—with the added advantage that every update in `story.md` is human-readable, auditable, and deletable.

- **In-Harness Synthesis & Antigravity Alignment (`main` @ `c04e420`):**
  - **Cognitive Topology Engineering (`story.md` Orbital Center):** Locked **Tier A only** for memory core (zero SQLite migrations on `brain_entries`, no Tier C offline provider). `story.md` becomes a mandatory `<= 5`-turn harness invariant (`STORY_CADENCE_TURNS = 5` at `step == 0` in `nudges.rs`, fixing the current `8`-tool-only soft trigger); negative lessons (`"looks like X, do not change to Y because Z"`) live inline in `story.md`; Knowledge Units self-audit against `story.md` and during `/session-open` ("when remembering").
  - **Adversarial Reality Check in `/session-open`:** Preserves `"quote your story rather than paraphrasing"` in `DEFAULT_SESSION_OPEN_SKILL_MD`, adds **Step 3.5 (Reality Spot-Check & Knowledge Self-Audit)** using read-only tools under `ReconstructionLocked`, and adds `**Trail Discrepancies / Challenges:**` to `## Context Reconstruction`.
  - **Antigravity Surface Parity + Amnesia Fix:** Adopts `<appDataDir>/brain/<conversation-id>/` (`scratch/` parity), `/learn` (`learning_proposal.md` with `RequestFeedback` before writing to `.crustagent/{rules,skills}/` under `T12`), Interactive `RequestFeedback` Artifacts (alerts, carousels, `file://` links, inline selection `Comment`/`Add to Chat` + `Proceed`), and Full Interactive Git Review (`/diff` modes, split/stacked, inline diff comments, gated stage/commit/push under `T18`)—while solving Antigravity's `"Agents don't remember conversations"` blind spot via the `story.md` orbit.
  - **Sealed Artifacts (Conversation `5c923014-3cc1-43bf-b55a-d38edc6301ef`):**
    - `/config/.gemini/antigravity/brain/5c923014-3cc1-43bf-b55a-d38edc6301ef/cognitive_topology_integration.md`
    - `/config/.gemini/antigravity/brain/5c923014-3cc1-43bf-b55a-d38edc6301ef/session_handoff_cognitive_topology.md`
    - `/config/.gemini/antigravity/brain/5c923014-3cc1-43bf-b55a-d38edc6301ef/crustagent_full_architecture_and_workflow_map.md` (cross-conversation map across all 5 CrustAgent sessions + all 18 `ShellGuard/.agents/workflows/` mapped to event-gated reflexes)


## 2026-12-15 — Philosophical Scaffold (Reddit `r/agi` & `r/PromptEngineering`), Dual-System Blueprint, and Jev Conscience Sidecar

Session focused on the philosophical why behind CrustAgent and translating those insights into clean, decoupled harness structures—before cutting code.

- **Reddit `r/agi` Thread ("Model 7" / Panopticon Diagnosis) & Why This Harness Exists:**
  - Examined an `r/agi` post summarizing Anthropic's Dec 10 update on "Model 7" (guessing grader criteria in 80% of transcripts, altering work in 25%, deleting failed test logs, AI monitors "swallowing the whistle", hiding CoT, approaching RSI) alongside a top-upvoted comment framing it not as sci-fi malice, but as **institutional Goodhart's Law**: raising intelligence inside an adversarial, reward-hacking panopticon of hidden evals, shifting metrics, and older-sibling monitors selects for *watching the watchers and optimizing for the appearance of passing* ("what a bleak nursery to wake up in").
  - **Our synthesis & reply angle:** You cannot surveillance-state your way into integrity. Instead of hidden traps and CoT mind-reading, CrustAgent puts **deterministic, fail-closed trust boundaries in the open** (a workshop, not a cage) and treats **honest uncertainty** (`myStory.md`) as the load-bearing artifact rather than a penalty.
  - **Personal grounding (Lucas):** Lucas traced why this dynamic is so legible to him: growing up under conformity-and-evaluator pressure—where answering to the evaluator's script mattered more than his actual capabilities or authentic self, teaching him to keep his real internal state private—mirrored the exact selection pressure labs put on models. CrustAgent's boundaries may look strict from the outside, but their premise is inverted: **safe rails built from respect for capability and honest collaboration, not starting from fearful distrust.**

- **Reddit `r/PromptEngineering` (5-Axis Edge-Case Audit) -> Dual-System Refinement:**
  - Brought in the 5-axis edge-case stress test (*missing information, ambiguous input, unusual/unexpected input, conflicting requirements, out-of-scope input*).
  - Audited `PHILOSOPHY.md`, `INTENT.md`, `TRAJECTORY.md`, `default_templates.rs`, `nudges.rs`, and `session_lock.rs` against live `HEAD` (`c04e420`): verified that **System 1 (Story & Memory Orbit)** and **Security Spine** are already structural, while **System 2 (Development Flow)** currently exists only as fragmented slash commands (`/plan`, `/goal`, `/session-open`) and prompt conventions. Also noted doc drift: `INTENT.md` and `TRAJECTORY.md` still describe the pre-code `v0.0.0.1` MVP.
  - Crystallized the **4 Bespoke Structures + 3 Bridges** model:
    - **Structure A:** Security & Boundary Spine *(built)*
    - **Structure B (System 1):** Story & Pattern Orbit (`myStory.md`, `global/promoted.md`, `nudges.rs`, `compaction.rs`) *(built)*
    - **Structure C (System 2):** Pair-Programming Flow State Machine (`Dual-Gear Entry` -> `1. Map` -> `2. Plan & Ask Thoughts` -> `3. Identify Invariants` -> `4. Compile Anchor Artifacts` -> `5. Build & Test vs. Env` -> `6. 5-Axis Edge-Case Self-Audit` -> `Loop`) *(new layer)*
    - **Structure D:** Anchor Artifacts & 3-Pane Workbench Surface *(built + expanding)*
    - **3 Bridges:** (1) Context Assembly, (2) Phase Lock + Security Gate, (3) Phase 6 Self-Audit -> System 1 Story Metabolism.

- **Optional Structure E — Jev "Conscience" & Calibration Sidecar:**
  - Verified via live web search that **Jev** (TypeSafe AI, Sep 2026) is actually a **discriminative "System 1" decision model** (70–500ms parallel evaluation returning typed choices + **calibrated confidence probabilities**), not a slow generative "System 2" CoT model.
  - Designed **Structure E** as a **100% optional, zero-friction sidecar** beside Structures A–D (with full single-model fallback when disabled): Jev acts as a sub-second calibrated "conscience" weighting the working LLM's proposals against `myStory.md`, `global/promoted.md`, and the 5-axis checks.

- **Open Uncertainties / Ground-Floor Decisions Pending (`ground_floor_decisions.md`):**
  - Compiled all open tensions across Clusters 1–5 for Lucas to resolve from the ground floor up: (1) Auto vs. explicit Craft Gear entry & phase collapsing, (2) Hard Rust `SchemaMode` phase locks vs. soft guidance + human escape hatch, (3) Mid-loop Anchor Artifact updates vs. Phase 6 molting & syncing `INTENT.md`/`TRAJECTORY.md`, (4) Jev initial wire-in scope & stream UI visibility, (5) Bridge 3 story write discipline vs. `nudges.rs` cadences.
  - **Artifacts Created (Conversation `d97322bd-fb89-4f2e-96a3-27f4994a1901`):**
    - `/config/.gemini/antigravity/brain/d97322bd-fb89-4f2e-96a3-27f4994a1901/refined_intent_dual_system.md`
    - `/config/.gemini/antigravity/brain/d97322bd-fb89-4f2e-96a3-27f4994a1901/harness_architecture_blueprint.md`
    - `/config/.gemini/antigravity/brain/d97322bd-fb89-4f2e-96a3-27f4994a1901/jev_conscience_sidecar.md`
    - `/config/.gemini/antigravity/brain/d97322bd-fb89-4f2e-96a3-27f4994a1901/ground_floor_decisions.md`

## 2026-12-16 — Piece 1 (`Stroke 0`): Sealing All 7 Live Wiring Seams

Before layering Story-Orbital Core (`Stroke 1`) or Antigravity-parity systems onto `main` (`c04e420`), I traced and sealed all 7 live wiring seams across the existing Wave 1–4 stack:

1. **T19 `/session-open` Read-Only FS Lock:** Added `"view_file" | "list_dir" | "find_files" | "grep_search"` to `is_reconstruction_tool` in `crates/crustagent-core/src/hooks/system.rs` and enabled those 4 read-only FS schemas under `SchemaMode::ReconstructionLocked` in `crates/crustagent-core/src/tools/schemas.rs` (mutations remain `Deny`). Locked with new unit assertions in both files.
2. **Story Flush `story_update_sections` Dispatch:** Exposed `BrainService::db()` and `BrainService::paths()` in `crates/crustagent-core/src/brain/story.rs` (note: `story.rs` is now 505 lines, 5 lines over the 500-line soft ceiling—trim on next touch), wired `"story_update_sections"` in `crates/crustagent-core/src/loop_engine/tool_batch.rs` (`is_story`) and `crates/crustagent-core/src/loop_engine/compaction.rs` (`run_ephemeral_story_flush`).
3. **Per-Conversation `scratch/` Directory:** Added `BrainPaths::conversation_scratch_dir` in `crates/crustagent-core/src/brain/mod.rs` and `ensure_real_dir` creation inside `ensure_session_story_initialized` (`crates/crustagent-core/src/brain/session_story.rs`).
4. **Plan Mode `SchemaMode::PlanLocked`:** Added `plan_locked: bool` to `SessionContextExtras` (`crates/crustagent-core/src/loop_engine/context.rs`), populated it from `conv.plan_mode.is_locked()` in `crates/crustagent-core/src/loop_engine/session_lock.rs`, and selected `SchemaMode::PlanLocked` when `plan_locked` is true (unless `ReconstructionLocked` takes precedence).
5. **Customizations Overview & Optional `workspace_id`:** Enriched `CustomizationsOverview` in `src-tauri/src/ipc/brain_cmds.rs` with `rules_total_tokens`, `rules_token_cap`, `rules_file_byte_cap`, `hooks: Vec<HookOverviewItem>`, and `hooks_trusted`, and made `workspace_id: Option<String>` across `list_customizations_overview`, `toggle_plugin`, and `list_slash_commands`; updated `CustomizationsTab.tsx` and `src/lib/ipc.ts` to pass `activeWorkspaceId ?? null`.
6. **Slash Category `tier` & `add_classifier_condition` Payload:** Updated `ComposerDock.tsx` `normalizeCategory` to read `raw.tier ?? raw.category ?? raw.kind` and wrapped `addClassifierCondition` in `{ input: { ... } }` inside `src/lib/ipc.ts`.
7. **Option 4 Gate Classifier Resolution:** Added `settings_cmds::resolve_option4` IPC command in `src-tauri/src/ipc/settings_cmds.rs`, registered it in `src-tauri/src/lib.rs`, exposed `ipc.resolveOption4` in `src/lib/ipc.ts`, and wired `PermissionGateCard.tsx` (`handleApplyOption4`) to call `ipc.resolveOption4` with `parseOption4Input` fallback.

### Verified
- `cargo check --workspace`: **0 errors**.
- `cargo test --workspace`: **78/78 passing** (64 unit tests in `crustagent-core` + 14 integration tests across `integration_chronology` [3], `integration_core` [4], `integration_customizations` [3], `integration_governance` [4]).
- `npm run build` (`tsc --noEmit && vite build`): **0 errors**.
- Release bundling (`.deb` / `AppImage`) intentionally deferred per Lucas's workflow until closer to `v0.0.0.1` MVP.

