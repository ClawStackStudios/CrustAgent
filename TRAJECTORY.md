# CrustAgent — TRAJECTORY.md

> [!NOTE]
> **Founding Pre-Code Pathway Trace (`v0.0.0.1`):** This document records the pre-implementation failure-mode trace (`T1`–`T11`) run before Issue `#1`. For post-MVP governance traps (`T12`–`T18`) and current shipped architecture, see [SECURITY.md](./SECURITY.md), [ARCHITECTURE.md](./ARCHITECTURE.md), and [`docs/`](./docs/index.md).

> **Pre-Code Load-Bearing Pathway Trace (`v0.0.0.1` MVP)**  
> Synthesized from 5 parallel deep-trace passes across CrustAgent's invariable pathways before cutting a single line of code.  
> **Companion Docs:** [INTENT.md](./INTENT.md) · [ARCHITECTURE.md](./ARCHITECTURE.md) · [SECURITY.md](./SECURITY.md) · [PROJECT.md](./PROJECT.md) · [PHILOSOPHY.md](./PHILOSOPHY.md)

---

## 1. Why This Document Exists

High-level architecture diagrams hide the hairline cracks where real software breaks: dangling symlinks, mid-stream HTTP 200 errors, orphaned `tool_call_id`s on cancel, WebKitGTK CSP mismatches, hard-delete crash resurrection, and KV cache busting.

Before moving **Issue #1** to `In Progress`, five independent research tracers walked each load-bearing pathway from entry to natural termination. This document consolidates their **exact technical contracts, discovered failure modes, cross-pathway reconciliations, and downstream impacts** across Issues `#1`–`#13`.

```mermaid
flowchart LR
    P1["Pathway 1<br/>Security Spine &amp; OpenRouter"]
    P2["Pathway 2<br/>Boundary, Gate &amp; Tools"]
    P3["Pathway 3<br/>ReAct Loop, Nudges &amp; Compaction"]
    P4["Pathway 4<br/>Two-Tier Brain &amp; SQLite"]
    P5["Pathway 5<br/>Tauri 2.0 UI, IPC &amp; Rendering"]

    P1 -->|"LlmClient + Redactor + reasoning_details"| P3
    P2 -->|"Boundary + Gate + ToolOutput"| P3
    P4 -->|"SQLite Schema + Brain Locks + Story"| P3
    P4 -->|"Artifacts &amp; Brain Snapshots"| P5
    P1 -->|"Keyring Status &amp; Models"| P5
    P3 -->|"HarnessEvent Channel (seq watermark)"| P5
    P5 -->|"GateDecision &amp; CancelToken"| P2

    style P1 fill:#172554,stroke:#60a5fa,color:#f8fafc
    style P2 fill:#3f0d12,stroke:#f87171,color:#f8fafc
    style P3 fill:#451a03,stroke:#fbbf24,color:#f8fafc
    style P4 fill:#1e1b4b,stroke:#a78bfa,color:#f8fafc
    style P5 fill:#064e3b,stroke:#34d399,color:#f8fafc
```

---

## 2. Critical Traps Caught Before Line 1 (Cross-Pathway Registry)

These are high-impact bugs or security vulnerabilities that tracing caught **before scaffolding**:

| # | Pathway | Trap Discovered | Architectural Fix Locked In |
| :--- | :--- | :--- | :--- |
| **T1** | P5 (Tauri CSP) | `SECURITY.md` §4's `connect-src 'self'` **blocks Tauri 2.0 `invoke()`** on WebKitGTK (`ipc:` / `http://ipc.localhost`). | Set prod `connect-src 'self' ipc: http://ipc.localhost https://ipc.localhost`, add `font-src 'self' data:` with bundled `@fontsource/inter` + `@fontsource/jetbrains-mono`, and configure `devCsp` for Vite HMR (`ws://localhost:1420`). |
| **T2** | P2 (Security) | **Dangling symlink escape** on `write_to_file`: `<ws>/link -> /etc/cron.d/pwn` passes naive `canonicalize(parent).join(leaf)` and writes outside workspace. | Build `security/boundary.rs` as an **iterative component-walker** calling `lstat` + `read_link` at every segment (including dangling targets) with a 40-hop `ELOOP` cap, resolving symlinks left-to-right before `..`. |
| **T3** | P2 (Security) | **In-workspace `.git/hooks` & `.git/config` write-to-RCE:** Auto-allowing workspace file writes lets an agent write `.git/hooks/pre-commit` or `core.sshCommand`, achieving RCE even in Secure Mode. | Gate all writes targeting `.git` or `.git/**` (`GateReason::ProtectedGitInternal`, `allow_prefix = false`) in both Secure and Turbo modes. Protect `~/.crustagent/brain/` from workspace FS tools too. |
| **T4** | P2 (Prefix) | **Shell metacharacter & Unicode bypasses** in `prefix.rs`: single `&` (`cargo test & evil`), `${x:=$(id)}`, and Bidi/Trojan Source overrides (`U+202E`, `U+2066..2069`). | Strict POSIX-subset lexer rejecting `&&`, `||`, `;`, `\|`, `&`, `$(`, `` ` ``, `${`, `<(`, `>(`, `<`, `>`, `(`, `)`, unquoted `\`, newlines, control chars, and Bidi overrides; forbid bare shell/escalation prefixes (`sh`, `bash`, `sudo`, `env`, `rm`, etc.). |
| **T5** | P1 (OpenRouter) | **Double reasoning & broken tool-use round-trip:** OpenRouter emits `delta.reasoning` AND `delta.reasoning_details` together; dropping `reasoning_details` causes HTTP 400 on Anthropic/Gemini reasoning tool turns. | Two-track extraction: exclusive UI precedence (`reasoning` > `reasoning_content` > `reasoning_details`) + independently accumulate raw `reasoning_details` persisted in `messages.reasoning_details_json` for tool-turn replay. |
| **T6** | P1 (OpenRouter) | **HTTP `200 OK` mid-stream errors & chunk-split UTF-8:** Provider errors arrive inside SSE JSON after HTTP 200; raw network chunks split multi-byte UTF-8 characters. | Sans-I/O byte-line `SseParser` buffering raw `Vec<u8>` to `\n` before UTF-8 decode; inspect `chunk.error` & `finish_reason == "error"` before normal deltas. |
| **T7** | P1 (Keyring) | **Locked D-Bus Secret Service deadlocks Tokio**; panic hook calling `redactor.read()` while write lock is held double-panics. | Use pure-Rust `keyring` v3 (`sync-secret-service` + `crypto-rust`, zero `libsecret-1-dev`/`libssl-dev`), run all keyring calls inside `spawn_blocking` + `10s` timeout, and use `try_read()` in `Redactor::redact`. |
| **T8** | P3 (ReAct) | **Orphaned `tool_call_id` bricks conversations (HTTP 400)** after mid-batch Deny/Cancel, compaction split, or crash. | Enforce **1:1 `tool_call_id` closure**: insert synthetic `role: "tool"` rows (`denied`/`skipped`/`cancelled`) for remaining batch calls; snap compaction cut to indivisible `(assistant + tool_results)` units; run `recover_interrupted_runs()` on boot. |
| **T9** | P3 (Compaction) | **Mid-turn compaction starting history on `assistant`** causes HTTP 400 on Anthropic/Gemini; nudges at top of prompt bust KV caches. | Prepend an ephemeral `role: "user"` anchor if verbatim tail starts on `assistant`; inject nudges strictly at **tail** (`<crustagent_nudge>`) using provider-safe role framing. |
| **T10** | P4 (Brain) | **Hard-delete crash resurrection:** Crashing between SQLite `DELETE COMMIT` and `.md` `fs::rename()` leaves the deleted entry on disk where a naive reconciler would re-import it. | Add `brain_file_state(target_key, dirty, last_hash, rendered_at)`: set `dirty = 1` inside the DB mutation txn; on startup/pre-flight, `dirty == 1` always re-renders from SQLite, while `dirty == 0 && disk_hash != last_hash` reconciles external edits. Enable `PRAGMA secure_delete = ON`. |
| **T11** | P5 (Rendering) | **Mermaid `<foreignObject>` WebKitGTK blank-text + SVG XSS** & Shiki Wasm violating `script-src 'self'`. | Use `rehype-highlight` (`lowlight` + `diff`, pure JS, zero Wasm); run Mermaid with `securityLevel: 'strict'`, `htmlLabels: false`, `suppressErrorRendering: true`, serialized render queue, and `DOMPurify` SVG sanitization forbidding `foreignObject`. |

---

## 3. Pathway-by-Pathway Architectural Contracts

### Pathway 1 — Security Spine & OpenRouter Inference Pipe
- **Pure-Rust Crate Spine (`crates/crustagent-core`):**
  - `keyring = { version = "3", default-features = false, features = ["apple-native", "windows-native", "sync-secret-service", "crypto-rust"] }` (pure-Rust `zbus` D-Bus + pure-Rust crypto -> **zero `libsecret-1-dev` or `libssl-dev` required**).
  - `reqwest = { version = "0.12", default-features = false, features = ["rustls-tls-native-roots", "json", "stream", "gzip", "brotli"] }` (no global request timeout on SSE; use `15s` connect timeout + `90s` idle-read timeout reset by `: OPENROUTER PROCESSING` keepalives).
  - `zeroize = { version = "1", features = ["serde", "derive"] }` (`SetApiKeyInput { key: Zeroizing<String> }` deserializes straight into zeroizing memory; `ApiKey` never derives `Debug` or `Serialize`).
- **Network Hardening:** `https_only(true)`, `min_tls_version(TLS_1_2)`, custom `redirect::Policy` **blocking** any redirect off `https://openrouter.ai`, per-request `Authorization: Bearer` header with `set_sensitive(true)` (never baked into long-lived `default_headers`), hardcoded `X-OpenRouter-Title: CrustAgent`, `X-Title: CrustAgent`, `HTTP-Referer: https://crustagent.app`.
- **Key Masking Guard:** Only reveal last 4 chars when `key.len() >= 12` (short invalid inputs render `"••••••••"` so nothing is echoed).
- **Redactor (`OnceLock<Arc<Redactor>>`):** Installed at earliest boot into both `tracing_subscriber` line writer and `std::panic::set_hook`. Scrubs exact active key (+ URL-encoded form), `sk-or-v1-[A-Za-z0-9_-]{8,}`, `sk-or-[A-Za-z0-9_-]{8,}`, `Authorization: Bearer ...`, and `OPENROUTER_API_KEY=...`.
- **Model Catalog (`/api/v1/models`):** Normalized to `ModelInfo` (`supports_tools`, `supports_reasoning`, safe `context_length` fallback, reject negative/router `"-1"` pricing), cached in `Arc<RwLock<_>>` + SQLite `app_settings` for instant offline cold-start.

---

### Pathway 2 — Workspace Boundary, Git Worktrees, Permission Gate & Tool Runtime
- **Boundary (`security/boundary.rs`):**
  - Component-wise `Path::starts_with` (never `str::starts_with`, preventing `/proj_evil` matching `/proj`).
  - Expand `~` / `~/` before anchoring (`~otheruser/...` fails closed as `OutsideBoundary`).
  - **Git Worktree vs. Submodule:** Both use a `.git` file with `gitdir:`; set `is_worktree = true` **only** when `<git_dir>/commondir` exists. `git_dir` / `git_common_dir` are metadata only—**never** added to `allowed_external_dirs`.
- **Permission Gate (`gate/*`):**
  - Strictly ordered 3-stage pipeline: `SafetyFloor -> Policy -> Prefix -> Async Coordinator`.
  - **Hard Safety Floor:** Distinguishes `HardBlock` (catastrophic `rm` permutations, `mkfs`, raw `dd`, fork bombs, `curl|sh`, keyring exfil probes like `secret-tool` / `security find-generic-password` / `cmdkey`) vs. `ForceGate` (`allow_prefix = false`, out-of-boundary targets). Explicitly allowlists benign virtual sinks (`/dev/null`, `/dev/std*`, read-only `/dev/zero`/`/dev/urandom`) to avoid false positives.
  - **Coordinator (`gate/mod.rs`):** `Arc<std::sync::Mutex<HashMap<GateId, PendingGateEntry>>>` (never held across `.await`), **insert-before-emit**, RAII `PendingGateGuard` (cleans up on cancel/timeout/panic and emits `gate_resolved`), and server-side re-validation of `AlwaysAllowPrefix` inside `resolve_gate`.
- **Tool Runtime (`tools/*`):**
  - **`view_file`:** 1-indexed inclusive, `O_NOFOLLOW`, 8 KiB binary/NUL probe, `.take(remaining_bytes + 1)` preventing single-line minified OOM, **500 lines / 40 KiB** cap.
  - **`find_files` & `grep_search`:** `ignore::WalkBuilder` in `spawn_blocking` with `follow_links(false)`, skipping `.git/`, `RegexBuilder::size_limit(10 MiB)` (linear-time ReDoS-safe).
  - **`write_to_file` & `replace_file_content`:** Shared `atomic_write` helper (sibling `.crustagent.tmp.<uuid>` with `create_new(true)` + `O_NOFOLLOW`, preserves existing permissions, `sync_data`, `fs::rename`, RAII unlink on error). `replace_file_content` preserves original `CRLF`/`LF` line endings and rejects 0-match or ambiguous multi-match cleanly.
  - **`run_command` & `kill_command`:** `sh -c <cmd>`, `stdin(null)`, Unix `pre_exec` `setpgid(0, 0)`, scrubbed env (`OPENROUTER_API_KEY`, `CRUSTAGENT_*` stripped; `GIT_TERMINAL_PROMPT=0`, `CI=true`), concurrent stdout+stderr reader tasks (zero 64 KiB pipe deadlock), **64 KiB head+tail truncation** (16 KiB head + 48 KiB tail so compiler/test errors survive), overlap-safe secret redaction, and `-pgid` `SIGTERM -> 250ms -> SIGKILL` **before** `child.wait()` (preventing PID reuse races).

---

### Pathway 3 — Multi-Turn ReAct Loop, Ephemeral Nudges & Compaction
- **KV-Cache-Friendly Context Assembly (`loop_engine/context.rs`):**
  - Fixed deterministic `tools` ordering (never `HashMap` iteration); omitted when `!model.supports_tools`.
  - Single consolidated `messages[0]` (`role: "system"`) ordered least-volatile to most-volatile:
    `[Core System + Brain Rules] -> [Workspace Metadata] -> [Tier 2 promoted.md] -> [Tier 1 myStory.md] -> [Latest Compaction Checkpoint]`.
  - Verbatim turns queried by strict monotonic integer `messages.seq > checkpoint.up_to_seq` (never wall-clock timestamps).
  - Token accounting: `ceil(utf8_bytes / 3.5) + 4/msg + schema_tokens` reconciled against OpenRouter `usage`, reset cleanly after compaction.
- **ReAct Loop (`loop_engine/mod.rs`):**
  - Single-flight lock per `conversation_id`; `max_steps = 25` with 1 final tool-free wrap-up turn so conversations never end on a dangling `role: "tool"`.
  - Malformed tool JSON / unknown tool returns a structured `role: "tool"` self-correction error (capped at 3 consecutive strikes).
  - Mid-batch `Deny` or `Cancel` writes synthetic `role: "tool"` (`denied`/`skipped`/`cancelled`) results for every unexecuted tool call in the batch, preserving 1:1 `tool_call_id` closure.
- **Ephemeral Nudges (`loop_engine/nudges.rs`):**
  - Built-in invariants: `builtin:trail` (8 non-brain tool calls since last story write), `builtin:reflect` (20 non-brain tool calls or 10 user turns), `builtin:pre_compaction` (event-driven). Organic `story_append`/`story_reflect` resets counters.
  - Delta triggering `(current - last_fired) >= cadence` persisted in SQLite `nudge_fire_state` (never `count % cadence == 0`); `turns`-cadence nudges evaluated **only** at `step == 0`.
  - Subsumption hierarchy (`pre_compaction > reflect > trail`), max 1 built-in + 2 custom coalesced into one tail `<crustagent_nudge>` block; never saved to `messages`.
- **Compaction (`loop_engine/compaction.rs`):**
  - Auto-trigger at `~78%` (`0.50..0.90` configurable) or manual `compact_conversation`.
  - **Phase A (Ephemeral Story Flush):** Max 3 steps, tools restricted strictly to Brain tools (zero Permission Gates), not persisted to `messages`; on error/overflow emits `StoryFlushSkipped` and proceeds to Phase B so compaction never deadlocks.
  - **Phase B (Atomic Tail Cut):** Partitions history into indivisible `UserUnit`, `AssistantFinalUnit`, and `AssistantToolGroup` blocks; snaps cutoff to a `UserUnit` (or `AssistantToolGroup` mid-turn fallback + ephemeral `user` anchor).
  - **Phase C (Rolling Summary):** Standalone tool-free summarization call merging previous checkpoint + prefix units (truncating oversized tool outputs inside summarizer input) -> redacted checkpoint saved to `compaction_checkpoints`. Raw `messages` remain intact for UI scrollback.

---

### Pathway 4 — Two-Tier Living Brain, Story Metabolism & SQLite Persistence
- **Bootstrap & Pragmas (`brain/mod.rs`, `brain/db.rs`):**
  - Reject symlinks at `~/.crustagent` / `~/.crustagent/brain`; enforce explicit `0o700` dirs and `0o600` files (`crustagent.db`, `.md`).
  - Per-connection pragmas on every open: `WAL`, `synchronous = NORMAL`, `foreign_keys = ON`, `busy_timeout = 5000`, `secure_delete = ON`, `temp_store = MEMORY`; downgrade guard on `schema_migrations`; `wal_checkpoint(TRUNCATE)` on exit.
  - Workspace identity: **opaque UUIDv4** + `UNIQUE(root_path)` so moving/renaming a folder updates `root_path` without breaking FKs or stories.
- **Source-of-Truth Sync (`brain/story.rs`):**
  - **SQLite-Authoritative + `dirty`-Flagged Deterministic Render + External-Edit Reconciler** under per-target `tokio::sync::Mutex` (`BrainLockRegistry`).
  - Short LLM-friendly entry IDs (`st_<10char>`, `pr_<10char>`), invisible HTML comment envelopes (`<!-- crustagent:entry id=... -->`), atomic `.tmp.<uuid>` (`0o600`) -> `sync_all` -> `rename`.
  - **Tier 1 vs. Tier 2 FK Separation:** Tier 1 (`story`) has `workspace_id NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE`; Tier 2 (`promoted`) has `workspace_id NULL` + `source_project TEXT` so deleting a project cleans its working story **without** wiping global promoted habits.
  - **Cold-Start Packing:** Tier 2 capped at `min(2k tokens, 5% ctx)`, Tier 1 capped at `min(4k tokens, 10% ctx)`. On overflow, pack all `open` entries first, fill with newest `verified` entries, render chronologically, and append a 1-line overflow pointer (never slice mid-entry).
- **Artifacts (`tools/artifacts.rs`):** Strict filename regex `^[A-Za-z0-9][A-Za-z0-9._-]{0,127}\.md$` (rejecting `..` and Windows reserved stems), `O_NOFOLLOW`, `2 MiB` cap, redacted, atomic write, `UNIQUE(conversation_id, filename COLLATE NOCASE)` UPSERT.

---

### Pathway 5 — Tauri 2.0 3-Pane Workbench, Typed IPC & Sanitized Rendering
- **Minimal Capabilities (`capabilities/default.json`):** `["core:event:default", "core:window:default", "core:app:default", "dialog:allow-open"]` on `["main"]` only. Zero `fs:*`, `shell:*`, `http:*`, `opener:*`.
- **Typed Error Envelope (`IpcError`):** `{ code, message, retryable, retry_after_secs? }` — every `From<CoreError>` passes `message` through `Redactor::redact`.
- **Boot-Time Tauri v2 `Channel<HarnessEvent>`:** 16 typed discriminated events carrying `{ conversation_id, turn_id, seq: u64 }`.
- **60fps Streaming Without Races:**
  - Rust `TauriEventSink` coalesces `text_delta`/`reasoning_delta`/`tool_call_output_delta` on a `25ms` window (flushing immediately before any control event).
  - Frontend `streamBuffer.ts` batches into `requestAnimationFrame`; 4 focused Zustand stores (`useWorkbenchStore`, `useChatStreamStore`, `useBrainPanelStore`, `useSettingsStore`, each `<250` lines); historical `<MessageTurn />` memoized, only active `<StreamingTurn />` hot.
  - Switching chats never cancels background turns (sidebar shows cyan streaming / amber pending-gate dots); `get_conversation_detail` returns `ActiveTurnSnapshot.last_seq` watermark so live channel events with `seq <= last_seq` are deduplicated cleanly.
- **Shared `<MarkdownView />`:** `react-markdown` (no `rehype-raw`) + `remark-gfm` + `rehype-highlight` (`lowlight` + `diff`) + `MermaidBlock` (`securityLevel: 'strict'`, `htmlLabels: false`, serialized render queue, `DOMPurify` SVG sanitization forbidding `foreignObject`, `isStreaming` deferral, `ErrorBoundary` fallback) + link click interception preventing WebView navigation hijacking.
- **Keyboard & Onboarding:** `Enter` guarded with `!isComposing`, `Esc` closes modals only, `Ctrl+.` stops active turn, `Ctrl+B` / `Ctrl+\` / `Ctrl+,` / `Ctrl+N` for navigation; deterministic empty states (`!keyring_available` -> `!configured` -> `0 workspaces` -> lazy conversation creation).

---

## 4. Consolidated SQLite Migration `001_initial` (Reconciled Across All 5 Pathways)

Baking these exact columns into **Issue #2** eliminates mid-milestone schema churn across Issues `#3`–`#12`:

| Table | Key Additions Beyond High-Level `ARCHITECTURE.md` ER | Driven By |
| :--- | :--- | :--- |
| `schema_migrations` | `(version INTEGER PRIMARY KEY, name TEXT, applied_at TEXT)` + downgrade guard | P4 |
| `workspaces` | UUIDv4 `id`, `UNIQUE(root_path)`, `git_common_dir`, `is_worktree`, `permission_mode` | P2, P4 |
| `conversations` | `turn_count`, `tool_call_count`, `last_story_write_tool_count`, `last_reflect_tool_count` | P3 |
| `messages` | `seq INTEGER NOT NULL` (`UNIQUE(conversation_id, seq)`), `tool_calls_json`, `tool_call_id`, `reasoning_details_json`, `status` (`complete`/`cancelled`/`interrupted`) | P1, P3 |
| `tool_runs` | `provider_call_id TEXT NOT NULL`, `call_index INTEGER NOT NULL`, `duration_ms INTEGER` | P3, P5 |
| `compaction_checkpoints` | `up_to_seq INTEGER NOT NULL` alongside `up_to_message_id` | P3 |
| `nudge_fire_state` | `(conversation_id, nudge_key, last_fired_count)` PK `(conversation_id, nudge_key)` | P3 |
| `brain_entries` | Short IDs (`st_...`/`pr_...`), `status` (`open`/`verified`), `content`, `source_entry_id`, `updated_at`, `CHECK` enforcing Tier 1 `workspace_id NOT NULL` (`ON DELETE CASCADE`) vs. Tier 2 `workspace_id NULL` | P4 |
| `brain_file_state` | `(target_key PRIMARY KEY, dirty INTEGER, last_hash TEXT, rendered_at TEXT)` | P4 |
| `artifacts` | `created_at`, `updated_at`, `UNIQUE(conversation_id, filename COLLATE NOCASE)` | P4 |

---

## 5. Immediate Issue-by-Issue Execution Impact

- **Issue #1 (Scaffold & CSP):** Cargo workspace (`crates/crustagent-core` + `src-tauri`); pure-Rust `keyring` + `rustls` + bundled `rusqlite`; boot `Redactor` (`OnceLock`) + redacted `tracing` + redacted panic hook first; fix `SECURITY.md` CSP (`ipc:`/`ipc.localhost` + `font-src`) + `devCsp`; bundle `@fontsource/inter` & `@fontsource/jetbrains-mono`; minimal `capabilities/default.json`; `RunEvent::Exit` root `CancellationToken`; 4 Zustand stores + `streamBuffer.ts`; sync `ARCHITECTURE.md` & `QUICKSTART.md`.
- **Issue #2 (Brain DB):** Implement reconciled Migration `001_initial` above, `0o700`/`0o600` perms, `PRAGMA secure_delete = ON`, `recover_interrupted_runs()`, and full FK/cascade/permission unit tests.
- **Issue #3 (Keyring & OpenRouter):** `SecretStore` (`spawn_blocking` + `10s` timeout + D-Bus probe), `ApiKey(Zeroizing<String>)`, non-deadlocking `Redactor::try_read()`, pinned `openrouter.ai` redirect policy, sans-I/O `SseParser` with two-track reasoning + `reasoning_details` + mid-stream HTTP 200 error tests.
- **Issue #4 (Settings & Streaming Proof):** One-way masked key entry, D-Bus unavailable diagnostic, cached + live `/api/v1/models` picker, zero-context onboarding states, `rAF`-throttled proof-of-life streaming chat.
- **Issue #5 (Boundary & Worktrees):** Iterative component-walker canonicalizer (`lstat` + `read_link`, dangling symlink & `ELOOP` tests), `commondir` worktree vs. submodule distinction, `~` expansion.
- **Issue #6 (Permission Gate):** 3-stage pipeline (`SafetyFloor -> Policy -> Prefix -> Coordinator`), `.git/**` write gating, single-`&` / `${` / Bidi rejection, insert-before-emit + RAII guard + server-side prefix validation.
- **Issue #7 (Core Tools):** `O_NOFOLLOW` + `.take()` capped `view_file`, `ignore`-backed `find_files`/`grep_search`, CRLF-preserving atomic `replace_file_content`, `setpgid` + scrubbed-env + head/tail-truncated `run_command` with `-pgid` kill before `wait()`.
- **Issue #8 (ReAct Loop & Cards):** Sequential tool gating with 1:1 `tool_call_id` synthetic closure on Deny/Cancel, `max_steps` wrap-up, `seq` watermark in `get_conversation_detail`, `ThinkingAccordion` / `ToolRunPill` / `PermissionGateCard` (driven by server `allow_prefix_option`).
- **Issue #9 (Left Sidebar):** Native `dialog:allow-open`, worktree grouping via `git_common_dir`, shared `<AllowedDirsEditor />`, background turn streaming/gate dots, monotonic `selectionRequestId`.
- **Issue #10 (Artifacts & Right Panel):** Strict filename validation, `COLLATE NOCASE` UPSERT, `MermaidBlock` (`htmlLabels: false` + `DOMPurify` + serialized queue + `ErrorBoundary`), `rehype-highlight` `diff`, XSS smoke test.
- **Issue #11 (Two-Tier Brain & Story):** `BrainLockRegistry`, `dirty`-flag crash recovery + external-edit SHA-256 reconciler, `story_append`/`story_reflect`/`brain_promote`/`brain_forget` (hard delete), token-budgeted `open`-first cold-start packing, `BrainInspector` UI.
- **Issue #12 (Nudges & Compaction):** Delta-triggered `NudgeScheduler` (`step == 0` guard, subsumption, tail `<crustagent_nudge>`), ephemeral Brain-only Story Flush + atomic-unit tail cut + rolling checkpoint + post-compaction Context Meter reset.
- **Issue #13 (MVP Sign-Off):** Full E2E walkthrough + `SECURITY.md` §5 OWASP audit + tag `v0.0.0.1`.
