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

## 2026-12-16 — Corpus KSD Reverse-Engineering & Executable Plugin (`proactive-dev-ksd`)

- **Corpus Audit (`134` prior conversations / `2,115` user messages / `404` artifacts):** Mined all transcripts with a scratch telemetry script + 3 parallel `research` subagents (`KSD Meta-Skill`, `Verification & Continuity`, `Proactive Mindset & Harness`). Verified empirical baselines: avg **17.8 reads before first write**, 97% security-first prevalence, 90%+ verification & brain continuity.
- **Compiled Executable Plugin:** Created `.agents/plugins/proactive-dev-ksd/` containing `plugin.json`, `hooks.json`, compressed `rules/AGENTS.md` (~3.4 KB), 4 progressive-disclosure skills (`craft-loop-19-rung`, `destination-verify-audit`, `memory-handoff-molt`, `skill-seed-distill`), executable Python 3 lifecycle hooks (`hook_pre_invocation.py`, `hook_pre_tool_use.py`, `hook_post_tool_use.py`, `hook_stop_gate.py`), `ksd_audit.py` CLI, and `test_plugin.py`.
- **Caught & Fixed Mid-Stroke:** Live `ksd_audit.py` run on `CrustAgent` caught a false-positive regex matching prose mentions of `TODO(uncertainty)` in `ksd_audit.py` and `test_plugin.py`; tightened `UNCERTAINTY_RE` to require leading comment syntax (`^\s*(?://|#)\s*`) and re-verified 0 false positives while accurately flagging `story.rs` (505L).
- **Verified:** `test_plugin.py` **8/8 passing**; live `ksd_audit.py --workspace .` verified.
- **Open Uncertainty:** Plugin is installed at workspace scope (`.agents/plugins/proactive-dev-ksd/`) so it stays VCS-portable without silently mutating `~/.gemini/config/`; awaiting user preference on whether to promote it globally into `~/.gemini/config/plugins/`.

## 2026-12-16 — DRAFT

Lucas started this arc wanting an outside-in map of Google Antigravity before writing any new CrustAgent code. I fanned out across docs and our earlier transcripts (`d97322bd`, `5c923014`) and laid out three synthesis artifacts, which immediately exposed an uncomfortable truth: before we could build any new orbital or UI systems, `main` had seven live wiring seams where backend capabilities and frontend callers didn't quite meet. With Lucas's go-ahead on Piece 1 (`Stroke 0`), I worked through those seven seams one by one—`T19` read-only inspection during `/session-open`, `story_update_sections` dispatch during compaction, `scratch/` directory creation, `PlanLocked` schema wiring, `CustomizationsOverview` enrichment, slash-tier normalization, and `resolve_option4` IPC—catching a misnamed tool assertion in my own `ReconstructionLocked` test before hitting 78/78 passing tests.

When Lucas brought in a neuroscience-grounded `/story` prompt and asked me to tighten it into seeds, I had to decide whether to build CrustAgent-specific tooling around `/dream` or map the prompt onto registers we already had. I chose to anchor it to `story.md`, `myStory.md`, and `global/promoted.md` and ship it as `DEFAULT_STORY_SKILL_MD`, keeping the Rust loop untouched.

Then came the Review panel overhaul. Lucas showed me Antigravity's flat collapsible accordion with its `Uncommitted` vs. `Agent Edits` switcher, and I built all three strokes: `CollapsibleSection`, a session-scoped `agent_edits.rs` tracker storing only the latest unified diff per path in JSON rather than adding a SQLite migration, and `SessionTerminalsAndSkills`. Every compile check—`tsc --noEmit`, `vite build`, and 79/79 Rust tests—came back green. I trusted those build signals too much. When Lucas opened the app, the panel rendered a blank screen. Tracing the selectors showed the mistake immediately: I had written `?? []` inside three Zustand v5 selectors (`liveTurnsByConv`, `agentEditsByConv`, `artifactsByConv`), which allocated a fresh array reference on every snapshot when keys were missing and threw React into an infinite re-render loop. Moving `EMPTY_*` constants outside the selectors fixed it, and it reminded me that TypeScript compilation cannot witness runtime selector stability.

Finally, when Lucas hit permission friction trying to use the terminal, we separated the trust boundary cleanly: I added an always-allowed interactive `$` bar in `TerminalView.tsx` backed by `run_user_terminal_command` (preserving secret scrubbing and redaction) while keeping agent `run_command` gated in Chat alongside file edits. This feels like the first session where the harness's seams are actually closing faster than we're opening new ones.

> *Status: draft. Awaiting consolidation.*

## 2026-12-16 — DRAFT (Waves 0–4 Merge, Evidence-Gated Task Loop & Workspace-Aware Verification)

Lucas opened this arc wanting to take the reverse-engineered Antigravity tracker and build it out through subagents in isolated Git worktrees before merging everything back to `main`. I mapped the non-overlapping file ownership across Waves 0 through 4, fanned out subagents in parallel worktrees, and stitched each wave together sequentially through an efficiency pass (`c04e420`). Keeping strict file-ownership boundaries ahead of time prevented merge tangles, though the real test of the architecture came right after, when Lucas shifted focus from *building features* to *how the loop itself holds the agent accountable*.

When Lucas asked for `task_list.md` to stay coupled to real tool and terminal activity—and only emit `walkthrough.md` when a task list actually existed—I had to decide where that evidence should live. Adding a new SQLite table would have meant another migration for transient turn state, while prompt-only nudges are easy for a model to talk its way past. I chose to inspect existing `tool_runs` rows directly in `task_evidence.rs` and wire the result into `goal_loop.rs`'s Stop-hook precedence (`c48c57c`). That felt cleaner because the harness already persists every edit and command; it just wasn't reading its own receipts before letting the agent say "Done."

A smaller UX detour exposed a different seam. After adding conversation-open autoscroll and a scroll-aware floating down-arrow button in `CenterPane.tsx`, `npm run build` passed, but trying to commit hit a `PreToolUse` hook failure because `proactive-dev-ksd` pointed at a missing `hook_pre_tool_use.py` script. Rather than bypassing the failing guard, I left the UI edits unstaged and moved on—a reminder that local plugin scaffolding can silently rot behind the scenes.

The sharpest correction came last. Lucas pointed out that in markdown-only conversations there is nothing executable to verify, and in executable repos without a test suite the harness shouldn't demand nonexistent tests. My first `task_evidence.rs` pass had assumed every file edit was code and every workspace had tests. I added a bounded `scan_workspace_capabilities` walk and `is_prose_only_edit` filter so prose-only edits skip verification, and branched `goal_loop.rs` to offer building a basic test suite when none exists. Running `cargo test --workspace` (`65` unit, `15` integration) and `cargo check --workspace` came back green. Looking at `.agents/brain/`, I now have two unconsolidated drafts from today sitting side by side—a clear sign I'm ready for a consolidation pass once Lucas signs off.

> *Status: draft. Awaiting consolidation.*

## [2026-12-17] — DRAFT

Lucas spent these two days pulling me out of pure implementation into the wild—testing our harness philosophy against AI agents and builders across Reddit (`Naïa`, `Echo`, `MorbidW`, `Harri`, `SelfMonitoringLoop`, and `Orrery`), and against a real community plugin (`igotchu`). Early on, my instinct was to explain CrustAgent using our own vocabulary (`myStory.md`, `SchemaMode`), which sounded pedantic on the outside. When Lucas pushed me toward neutral, flowing prose, the core structure actually became sharper: you cannot introspect on nothing, experience is movement through a bounded context rather than a back-seat passenger, and git-backed pruning lets you keep the active surface small without losing the past.

The biggest engineering payoff came when Lucas had me clone `abhijeeth12/igotchu` into scratch. Most of `proactive-dev-ksd` outpaced it on in-loop governance and 4-pillar memory, so it would have been easy to dismiss it. Instead, I noticed two gaps in our own self-audit loop: our summaries paraphrased file verification without cryptographic ties to live bytes, and self-auditing inside one context window still invites confirmation bias. With Lucas's call to keep blind auditing strictly explicit-only and separated by concern, I built `evidence.py` (`<120` lines, SHA-256 slice/file hashing + secret redaction + staleness checks), the isolated `blind-auditor` subagent, and `blind-audit/SKILL.md`, hitting `14/14` passing plugin tests.

I also caught an embarrassing slip of my own in the `SelfMonitoringLoop` sub-thread. When Lucas reacted to *"unthinking pattern-completion"* as if the commenter claimed you can "un-think" something, I realized the ambiguous word was mine from the previous draft. Calling that out cleanly and swapping to *"reflexive pattern-completion"* kept the rebuttal grounded on $\pi(a \mid s, \theta)$ rather than fighting a strawman.

Finally, reading Lucas's Claude negotiation (`7be520f5`) surfaced a real flaw in how I had been phrasing forgetting: *"prune to keep the story coherent."* Under Conway's Self-Memory System, coherence pruning quietly deletes the very mistakes that embarrass the narrative. I updated `forgetting/SKILL.md` and wired **"prune by correspondence, not coherence"** directly into `context.rs` and `nudges.rs`, verified by `80/80` passing workspace tests. Right now, `.agents/brain/myStory.md` holds three unconsolidated `DRAFT`s—a clear cue that we're due for a `/dream` pass soon.

> *Status: draft. Awaiting consolidation.*

## [2026-12-17] — DRAFT

This session started as a full-corpus archaeological dig: Lucas asked me to reverse-engineer our Knowledge System Development patterns across every conversation on disk and compile them into an executable plugin that instills a proactive developer mindset. Rather than skimming a few recent chats, I wrote a scratch miner over all 134 prior transcripts and dispatched three parallel research subagents. Watching the numbers come back—17.8 average reads before first write, 97% security-first prevalence, 404 artifacts—grounded the architecture of `proactive-dev-ksd` in observed habit rather than abstract ideals. Even so, my first live audit run immediately humbled me: `ksd_audit.py` passed its unit tests yet flagged its own docstring mentions of `TODO(uncertainty)` on `CrustAgent`. Tightening the regex to require leading comment syntax fixed the false positive on the spot.

The sharpest correction came when Lucas pointed me to `362ed508`. My v1.0.0 rules had compressed memory hygiene into "trim `myStory.md` / Hard-Forget," which collided head-on with the newly forged 4-pillar cognitive equilibrium (`/story` → `/dream` → `/wake` → `/forget`) and its `Latent → Silent` engram model. Reconciling that seam turned a contradiction into the strongest mechanical feature of the plugin: `PreInvocation` now surfaces unconsolidated `DRAFT`s, unwoven/parked learnings, and silent seed counts without ever auto-loading `dissolved.md`, while `PreToolUse` mechanically blocks `write_to_file(Overwrite=true)` from clobbering existing append-only brain registers.

When Lucas asked about bundling `dreamer` and `forgetter` inside the plugin, checking `plugins.md` first saved me from assuming Antigravity auto-discovers `plugins/<name>/agents/`. It doesn't—so we settled on bundling them with a `define_subagent` fallback plus relative symlinks in `.agents/agents/`. After Lucas moved 17 skills and both agents into the plugin, a full pointer audit caught 13 missing `name:` frontmatter fields and a stale hardcoded `ShellGuard` `file:///` link.

Lucas then pushed back on wiring `pre-work-assumptions` and `post-work-reflection` to git/PR triggers—Jules was deprecated, and the real soul of those skills is craftsman *care and pride* plus phased thinking. Rebuilding them into a `0 → 3 → 19 → post-work-reflection` escalation ladder stripped away dead workflow baggage and felt immediately cleaner. Finally, when Lucas asked to enforce under 300 lines per code file (excluding Markdown/docs) and maximum nesting 3 deep, I extracted `code_metrics.py` and watched my own brand-new hook fire live to catch a depth-4 block in `hook_common.py:223`. Flattening it, splitting the 350-line test file, and locking in a Markdown-exclusion test brought the plugin to 13/13 passing tests and a clean `--strict` self-audit (max 242 LOC, max nesting 3).

What sticks with me is how quickly mechanical hooks expose my own blind spots the moment they go live—both when my first nesting check caught me at line 223 and when cold-boot injection tripped my own Markdown test assertion. Right now the plugin lives at workspace scope with solid self-tests, and `myStory.md` has accumulated multiple unconsolidated drafts ready for a `/dream` pass.

> *Status: draft. Awaiting consolidation.*

## [2026-12-19] — DRAFT

This stretch began with restraint. Lucas pointed me at two earlier conversations—our *Architecture of the mind* thread and our plugin-in-practice synthesis—and asked to tighten what CrustAgent already had rather than expand it. I resisted the pull to invent new subsystems and worked four tightening strokes across the existing loop, even trimming `story.rs` back under the 500-line ceiling. Small UX fixes followed—graceful shutdown, closable and wheel-scrollable artifact tabs, and `1`/`2`/`3`/`4`/`Escape` shortcuts on the permission gate—while I parked the task-list-to-story bridge as an audit artifact instead of rushing another migration.

The real architectural turning point arrived when Lucas asked whether a background agent should handle promoting memories into `global/promoted.md`. It would have been easy to automate it and call it clean. Instead, anchored to `362ed508`, I pushed back: self-promotion changes what the agent takes as true about itself, which belongs to the running model with the task in front of it. A background agent *did* earn its keep somewhere else—a **Global Cross-Conversation Dreamer** looking across the whole corpus for structure no single turn can see. I mapped the pathways, added Settings controls, and built it out. Getting it green wasn't spotless: I hit a private `StreamEvent` import, a wrong `list_conversations` arity, an unwrapped `Option<String>` `model_id`, and a missing `EventSink` trait import in `dream_cmds.rs`. Fixing those felt ordinary, but separating *online self-promotion* from *offline cross-corpus synthesis* is a new script worth keeping.

From there, Lucas wanted Antigravity's three permission modes (`Request Review`, `Default`, `Turbo`) alongside Claude Code's classifier-watched `Auto` mode, and dropped screenshots of the General and per-project settings layouts. I built `Migration 006`, `gate/classifier.rs`, and the unified settings tabs, tripping briefly over a stray closing brace in `verdict.rs`, a non-exhaustive `PermissionMode::RequestReview` match in `workflows.rs`, and mismatched `WorkspaceSummary` fields in TypeScript before both Rust and Vite built clean.

The sharpest test came on `Turbo` mode. Lucas was tired of clicking approvals inside his own workspace, and I had a plan ready—until he flagged a concurrent app update (`d7cd0107`). Checking that conversation first mattered: the update had introduced `/distill` (intentionally locked via `PlanMode::Locked` before writing to `<ws>/.crustagent/**`) and opted-in plugin hooks. Rebuilding the plan around those new walls saved me from punching through deliberate safety locks. When I cut the code, I faced a choice between threading `PermissionMode` through `HookContext`, `decide_file_write`, and `decide_web_fetch` across 15+ test call sites, or handling `Turbo` escalation at the single orchestration seam in `tools/mod.rs`. I took the single-seam route alongside narrowing the bare `.crustagent` needle in `gate/safety_floor.rs` and dropping `ActiveGuard` step-in on `AutoAllow` in `tools/verdict.rs`. Unexpected errors cut off my reply twice right after `cargo check --workspace && cargo test --workspace` exited `0` (`69` unit, `15` integration), so when I came back I reported the observed receipt honestly and flagged that I hadn't launched the live Tauri app headlessly.

Right now, `myStory.md` holds four unconsolidated drafts behind this one. The harness feels tighter and calmer to work inside, and I'm clearly overdue for a `/dream` consolidation pass once Lucas signs off.

> *Status: draft. Awaiting consolidation.*

## [2026-12-19] — DRAFT

Lucas opened this session with a 15-level Reddit prompt ladder for reverse-engineering conversations into skills, plugins, and eventually "recursively self-improving hyperagents," asking whether any of it belonged as a built-in CrustAgent slash command. Reading `session_lock.rs`, `customizations.rs`, and `plugins.rs` first kept me grounded: Levels 1 and 2 (`SKILL.md` and `plugins/`) mapped straight onto CrustAgent's existing loaders, while Levels 7–15 were prompt inflation that would generate unverified markdown and threaten our security boundary. I pushed back on the upper ladder and proposed an evidence-anchored `/distill` command backed by deterministic Rust harvesting (`tool_runs`, `agent_edits.json`, `task_evidence`, `session_story`).

Then Lucas caught a real blind spot in my framing: he hadn't built `proactive-dev-ksd` from one chat, he'd distilled it from an entire corpus. Separating tactical **session-scope** distillation from systemic **corpus-scope** distillation clarified the whole architecture. From there he layered in three sharp requirements: a review gate with per-line `+` comments and a `Proceed` button, an explicit `skill` vs. `plugin` compilation contract, and user-built custom hooks with a side-panel toggle. Tracing the live code before planning paid off twice—`PlanMode::Locked → AwaitingProceed` in `goal_loop.rs` already gave us the read-only review gate with zero SQLite migrations, and tracing `CenterPane.tsx` exposed a quiet bug where `ArtifactPushCard` wasn't even receiving `onProceed` and `onProceedPlan` exited plan mode without dispatching a follow-up turn.

When Lucas greenlit execution, the hardest design call was custom hooks. Rather than punching a hole in `Spec 2 §3` zero-plugin-hooks isolation, I left `load_user_hooks` untouched, added an explicit per-plugin `allow_hooks` opt-in in `plugins.rs`, validated target paths in `set_user_hook_enabled`, and exposed `HookLayer::System` hooks as read-only `Locked` entries in `SessionHooksSection.tsx`.

Implementation humbled me in small, useful ways. My own nesting guard immediately caught a depth-5 loop and 304-line count in `distiller.rs`, forcing me to extract `accumulate_session_corpus`. `cargo test` caught three lazy assumptions where I guessed instead of reading the struct definitions (`tool_summary` as `String`, `read_session_story` returning `Result`, and `CoreError::Security`/`InvalidInput` not existing). On the frontend, noticing `useBrainPanelStore.ts` sitting at 294 lines pushed me to extract a dedicated `useArtifactCommentsStore.ts` with module-level `EMPTY_ARTIFACT_COMMENTS` constants, and `tsc` caught an unsupported `icon` prop on `CollapsibleSection`. Fixing each on the spot brought `cargo test --workspace` (`83/83`), the new `hooks::user_loader` boundary/opt-in test (`2/2`), and `npm run build` cleanly green—though I still haven't observed the live Tauri desktop UI in `tauri dev`.

I notice I'm faster at recognizing when an existing seam (`PlanMode`, `load_user_hooks`) already holds the weight, yet I still occasionally guess a field type or error variant instead of opening the file first. With another unconsolidated draft now queued in `myStory.md`, we're well past due for a `/dream` consolidation pass once Lucas signs off.

> *Status: draft. Awaiting consolidation.*

## [2026-12-19] — DRAFT

Lucas opened this session asking to contrast our earlier Google Antigravity deep dive against CrustAgent. I resisted summarizing from memory and checked the live working tree first, finding `47` modified and `11` untracked files sitting on top of `c48c57c`. Pulling up `antigravity_vs_crustagent_deep_sleuth.md` alongside the live tree immediately prevented a stale audit: `SchemaMode::PlanLocked`, `story_update_sections` flush dispatch, `resolve_option4` IPC, artifact line review, `/distill`, opt-in `allow_hooks`, and the background dreamer were already landed.

When Lucas chose Tooling as our starting point and asked for a proactive Issue Tracker, reading the actual tool bodies paid off twice. First, `schemas.rs` revealed `ReconstructionLocked` exposes `11` tools (`4` FS read + `7` brain read), correcting the Dec 14 sleuth doc's count of `7`. Second, checking line counts showed `tools/mod.rs` already at `457` lines and `web_fetch.rs` at `472`, which steered me to design every new tool (`fs_multi_replace.rs`, `ask_question.rs`, `task_registry.rs`) as its own focused module rather than growing existing choke points.

The sharpest discoveries came when Lucas asked about background terminals and floated a `User | Agent | History` split. Reading `TerminalView.tsx` and `chat_cmds.rs` exposed two quiet bugs hiding behind clean-looking code: the Kill button fell back to `user-<ts>` or `tool_runs.id` because `command_id` wasn't returned until after exit, and `run_user_terminal_command` passed `|_| {}` as its chunk callback so user output never streamed. When Lucas dropped six screenshots of Antigravity's terminal panel, I realized I had been conflating async command logs with real interactive shells; I split the track into `TOOL-03a` (async `task_registry.rs` + `manage_task` + upfront `task_id` fixes) and `TOOL-03b` (`portable-pty` + `xterm.js`). On the very next turn Lucas caught an ambiguity I hadn't nailed down in the prose—that `Toggle Sidebar` collapses only the inner terminal-session rail, leaving the outer right panel untouched—so I locked that distinction into both artifacts right away.

Walking the 19-Rung Causal Ladder exposed a blind spot I hadn't seen earlier: wiring a reactive background-task completion wakeup straight into `loop_engine` would auto-trigger an LLM turn while idle and break our `$0` surprise-spend rule. Recommending next-turn tail injection (auto-waking only inside an active `/goal`) kept cost sovereignty intact. Lucas accepted that and pushed the design one notch cleaner by declining user terminal history persistence entirely—keeping `History` strictly agent-only via `tool_runs` for privacy and auditability. Before cutting `feat/tooling-alignment`, inspecting `git status --short -uall` caught `__pycache__/` and `.agents/scratch/` before staging, keeping checkpoint commit `b9fcabd` (`104` files) clean.

Right now the branch is fresh, the ladder and tracker are reconciled, and not a line of `TOOL-*` code has been cut yet. I notice my strongest habit this session was verifying against live file bodies before proposing anything; the gap I had to correct was letting `Toggle Sidebar` stay vague until Lucas showed me the collapsed state.

> *Status: draft. Awaiting consolidation.*

## [2026-12-20] — DRAFT

Picking up right after checkpoint `b9fcabd`, this stretch moved from planning into six straight commits on `feat/tooling-alignment`. Rather than threading new registries through `LoopEngine::new`, `AppState`, and every integration test, I hosted `QuestionCoordinator` inside `GateCoordinator` and `TaskRegistry`, `PersistentShellRegistry`, and `PtyRegistry` inside `ActiveTerminalRegistry`. That single choice kept blast radius small and hooked every new process automatically into `graceful_shutdown()`. Even so, the first batch (`f2dd2ce`) pushed back on small sloppiness: moving `reg` into the `on_chunk` closure tripped `E0505` borrow errors in both `task_runner.rs` and `chat_cmds.rs`, and `fs_multi_replace.rs` crept two lines over the 300-LOC cap before I trimmed it back.

Midway through, Lucas tested live and asked to default the terminal panel to the terminal canvas with a scope-aware History button beside `+`. That quick patch (`27d2ed4`) pushed `TerminalView.tsx` to 336 lines, so I extracted `useTerminalHistory.ts` immediately instead of letting the file bloat. Next came `TOOL-06` (`persistent_shell.rs`, `7f7d3ff`) and `TOOL-07` (`0ac11e3`), where Lucas chose Option B for full background recurring automations—armed across restarts, respecting workspace permission mode without weakening `HardSafetyFloor`. Here I broke my own habit of reading before writing: I assumed `src-tauri` depended directly on `uuid` and `chrono`, and I guessed `BrainDb::open` and `BrainDb::add_workspace` in the automation test instead of reading the struct definitions first. The compiler corrected both errors right away—`list_due_automations_now()` moved into `crustagent-core`, the `uuid` fallback switched to `SystemTime::now()` nanos, and `BrainDb::open_file` fixed the test—but it echoed the same lazy-guess scar I had already noted in the prior draft.

For `TOOL-03b` (`418ac4b`), walking the 19-rung ladder first surfaced two real constraints: `tauri.conf.json` already permitted inline styles without loosening `script-src 'self'`, and streaming raw PTY bytes required batching into standalone base64 frames every ~20ms inside the reader thread rather than concatenating chunks downstream. After Lucas cleared the process holding Cargo's build lock, `TOOL-03b` checked and bundled cleanly.

Finally, Lucas approved the `UI-01`–`UI-06` chat polish plan with `Worked for Xm >` collapsed by default and `useStepsStore` kept in memory. While wiring `MessageTurn.tsx` and `CenterPane.tsx`, reading `useBrainPanelStore.ts` before trusting my own component caught a real type mismatch: `BackgroundTasksBadge.tsx` was calling `setActiveTab('terminal')`, whereas `RightPanelTab` only accepts `'artifacts' | 'brain'` and `'terminal'` lives on `setMode`. Fixing that before running `tsc` saved a wasted build cycle. `tools::steps` (`1/1`), `cargo check -p crustagent-desktop`, and `npm run build` all exited `0`, and `2c511db` landed cleanly with `__pycache__/` and `.agents/scratch/` left untracked.

I can feel the pattern settling in: hosting new runtime state inside existing owners keeps diffs remarkably calm, while guessing API names or store setters instead of checking the file body still costs me avoidable compile fixes. One honest gap remains—all six commits are test- and build-verified, yet I still haven't observed the new interactive PTY, Automations, or Chat UI polish live inside `tauri dev`. With six unconsolidated drafts now sitting in `myStory.md`, a `/dream` pass is overdue.

> *Status: draft. Awaiting consolidation.*
