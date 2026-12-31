# CrustAgent — PROJECT.md

> [!NOTE]
> **Founding `v0.0.0.1` Milestone Board:** This document preserves the original MVP issue breakdown (`#1`–`#13`). Subsequent Waves `1`–`4` and Migrations `004`–`010` have shipped on top of this baseline; see [`docs/`](./docs/index.md) and [ARCHITECTURE.md](./ARCHITECTURE.md) for current architecture and capabilities.

> **Meta-Build Board:** GitHub Projects / Milestone / Issues tracker for **CrustAgent**.  
> **Active Milestone:** `v0.0.0.1` — MVP: Core Pair-Programming Loop  
> **Specs:** [INTENT.md](./INTENT.md) | [ARCHITECTURE.md](./ARCHITECTURE.md)

---

## Working Conventions

1. **One Issue at a time:** Move an Issue `Todo` → `In Progress` → `Done` (with commit/verification notes).
2. **Respect the grain:** Follow the dependency graph—never build UI or loop layers on top of unverified security/storage seams.
3. **Definition of Done:** Every Issue must satisfy all acceptance criteria, pass `cargo test` / `tsc --noEmit` where applicable, and update `.agents/brain/myStory.md` with what was traced, verified, and left open.
4. **Scope discipline:** If a new idea falls outside `v0.0.0.1` (e.g., MCP, sub-agents, browser tools), log it under **Future Backlog** rather than expanding active MVP Issues.

---

## Milestone `v0.0.0.1` — MVP: Core Pair-Programming Loop

**Progress:** `12 / 13` Issues Closed (`#13` Automated Gates Green — Live Desktop Pass Pending)

| Issue | Title | Phase | Labels | Depends On | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **#1** | Tauri 2.0 + Rust + React/TS/Tailwind App Skeleton & CSP/IPC Baseline | Phase 1 | `phase-1`, `scaffold`, `security` | — | `Done` |
| **#2** | `~/.crustagent/brain/` Directory Layout & SQLite Schema (`crustagent.db`) | Phase 1 | `phase-1`, `rust`, `brain`, `db` | #1 | `Done` |
| **#3** | OWASP Keyring Storage & OpenRouter Streaming Client | Phase 1 | `phase-1`, `rust`, `security`, `openrouter` | #1 | `Done` |
| **#4** | Settings Modal & Proof-of-Life Streaming Chat | Phase 1 | `phase-1`, `ui`, `openrouter` | #2, #3 | `Done` |
| **#5** | Workspace Path Canonicalization, Git Worktrees & Allowed External Dirs | Phase 2 | `phase-2`, `rust`, `security` | #2 | `Done` |
| **#6** | Permission Gate Engine (Secure/Turbo, Prefix Rules & Hard Safety Floor) | Phase 2 | `phase-2`, `rust`, `security` | #5 | `Done` |
| **#7** | Minimal Workspace & Terminal Tool Runtime | Phase 2 | `phase-2`, `rust`, `tools` | #5, #6 | `Done` |
| **#8** | Multi-Turn ReAct Agent Loop & Inline Tool/Gate UI Cards | Phase 2 | `phase-2`, `rust`, `ui`, `core-loop` | #4, #7 | `Done` |
| **#9** | Left Sidebar: Projects, Git Worktrees & Conversation History | Phase 3 | `phase-3`, `ui`, `db` | #5, #8 | `Done` |
| **#10** | Artifact Tool (`write_artifact`) & Right-Side Markdown/Mermaid/Diff Panel | Phase 3 | `phase-3`, `rust`, `ui`, `artifacts` | #8 | `Done` |
| **#11** | Two-Tier Brain & Story Engine (`myStory.md`, `global/promoted.md`, Hard-Forget) | Phase 4 | `phase-4`, `rust`, `ui`, `brain` | #2, #10 | `Done` |
| **#12** | Periodic Nudges (Built-in + Custom) & Token-Aware Compaction | Phase 4 | `phase-4`, `rust`, `ui`, `core-loop` | #8, #11 | `Done` |
| **#13** | `v0.0.0.1` End-to-End Integration Verification & OWASP Audit | Sign-off | `mvp`, `qa`, `security` | #9, #10, #11, #12 | `In Progress` |

---

## Issue Specifications

### Phase 1 — Skeleton & Security Spine

#### Issue #1: Tauri 2.0 + Rust + React/TS/Tailwind App Skeleton & CSP/IPC Baseline
- [ ] Verify local Rust, Cargo, Node, and Tauri 2.0 Linux system dependencies (`webkit2gtk`, `libssl`, `libsecret`).
- [ ] Initialize Tauri 2.0 app (`src-tauri/` + React/TypeScript/Vite/Tailwind frontend).
- [ ] Configure strict CSP and minimal Tauri capability ACLs (`capabilities/default.json`).
- [ ] Create baseline Rust module tree and verify clean `cargo check`, `tsc --noEmit`, Vite build, and IPC ping round-trip.
- [ ] Initialize `.gitignore` excluding secrets, build artifacts, and local DBs.

#### Issue #2: `~/.crustagent/brain/` Directory Layout & SQLite Schema (`crustagent.db`)
- [ ] Idempotently bootstrap `~/.crustagent/brain/` (`crustagent.db`, `global/promoted.md`, `projects/`, `conversations/`) with `0700` permissions.
- [ ] Implement versioned SQLite migrations (WAL mode, foreign keys enforced) per [ARCHITECTURE.md](./ARCHITECTURE.md#3-on-disk-brain-layout--sqlite-schema).
- [ ] Implement typed Rust CRUD repository with unit tests on temp/in-memory DBs.

#### Issue #3: OWASP Keyring Storage & OpenRouter Streaming Client
- [ ] Implement OS credential store wrapper (`keyring` + `zeroize`) with backend-only isolation and masked status IPC.
- [ ] Implement central secret redaction filter (`sk-or-v1-...` + exact active key) with unit tests.
- [ ] Implement OpenRouter `/api/v1/models` sync + `/api/v1/chat/completions` SSE streaming parser (reasoning, content, tool calls, usage) with hardcoded `X-OpenRouter-Title: CrustAgent`, `X-Title: CrustAgent`, and `HTTP-Referer: https://crustagent.app`.

#### Issue #4: Settings Modal & Proof-of-Life Streaming Chat
- [ ] Settings UI for API key entry/rotation/removal (masked status only), model catalog sync & selection, and global Secure/Turbo default.
- [ ] End-to-end streaming chat turn verifying Rust <-> OpenRouter SSE <-> Tauri event <-> React rendering and `CrustAgent` OpenRouter attribution.

---

### Phase 2 — Core Tool Runtime & Permission Gate

#### Issue #5: Workspace Path Canonicalization, Git Worktrees & Allowed External Dirs
- [ ] Implement canonical path resolver handling symlinks, `..` traversal, and non-existent leaf targets for new file creation.
- [ ] Support Git worktrees (`.git` file `gitdir:` resolution) alongside standard repos and plain folders.
- [ ] Implement per-project Allowed External Directories lookup and boundary classification (`InsideWorkspace`, `InsideAllowedExternal`, `OutsideBoundary`) with unit tests.

#### Issue #6: Permission Gate Engine (Secure/Turbo, Prefix Rules & Hard Safety Floor)
- [ ] Async oneshot gate coordinator pausing the agent loop until `AllowOnce`, `AlwaysAllowPrefix`, or `Deny`.
- [ ] Enforce Secure vs. Turbo matrix (auto-allow in-boundary reads/writes; always gate out-of-boundary ops; gate `run_command` in Secure, auto-allow in Turbo).
- [ ] Injection-aware prefix matcher rejecting `&&`, `||`, `;`, `|`, `$(`, backticks, and newlines.
- [ ] Hard Safety Floor blocking/gating catastrophic commands and out-of-boundary escapes even in Turbo mode, verified with unit tests.

#### Issue #7: Minimal Workspace & Terminal Tool Runtime
- [ ] Implement tool schemas (requiring `toolSummary` & `toolAction`) and Rust executors for: `view_file`, `list_dir`, `find_files`, `grep_search`, `write_to_file`, `replace_file_content`, `run_command`, `kill_command`.
- [ ] Route all tools through boundary checks, permission gate, output truncation caps, cancellation, and secret redaction.

#### Issue #8: Multi-Turn ReAct Agent Loop & Inline Tool/Gate UI Cards
- [ ] Multi-turn Rust ReAct loop with context assembly, sequential tool execution, denial feedback, persistence, and `CancellationToken` stop support.
- [ ] Center Pane UI: collapsible reasoning/thinking blocks, structured tool activity cards, interactive inline Permission Gate cards, and Stop/Cancel button.

---

### Phase 3 — Artifacts & 3-Pane Workbench

#### Issue #9: Left Sidebar — Projects, Git Worktrees & Conversation History
- [ ] Project/workspace switcher with native folder dialog, worktree badges, and per-project settings modal (Secure/Turbo override, allowed external dirs, saved prefix rules).
- [ ] Per-project conversation history (new, resume, rename, delete, search) persisted in SQLite.

#### Issue #10: Artifact Tool (`write_artifact`) & Right-Side Markdown/Mermaid/Diff Panel
- [ ] Rust `write_artifact` tool saving under `~/.crustagent/brain/conversations/<conv-id>/artifacts/` and emitting live UI updates.
- [ ] Collapsible Right Panel with artifact switcher tabs and sanitized Markdown rendering (GFM, syntax highlighting, Mermaid diagrams, diffs; zero raw HTML XSS).

---

### Phase 4 — Brain, Story, Nudges & Compaction

#### Issue #11: Two-Tier Brain & Story Engine (`myStory.md`, `global/promoted.md`, Hard-Forget)
- [ ] Embed Brain/Story instructions and auto-load `global/promoted.md` + active project `myStory.md` into context.
- [ ] Implement `story_append`, `story_reflect`, `brain_promote`, and `brain_forget` (**hard delete** from files and SQLite).
- [ ] Add Right Panel Brain Inspector tab displaying active `myStory.md` and `global/promoted.md` live.

#### Issue #12: Periodic Nudges (Built-in + Custom) & Token-Aware Compaction
- [ ] Ephemeral nudge injector with built-in non-configurable invariants (trail, reflect, promote, forget) + Settings UI for custom user nudges (turn or tool-call cadence).
- [ ] Live token meter in Center Pane + automatic (~75–80%) and manual compaction with pre-compaction Story Flush and SQLite checkpoints.

---

### MVP Sign-Off

#### Issue #13: `v0.0.0.1` End-to-End Integration Verification & OWASP Audit
- [x] Automated verification gate (`cargo test --workspace` 77/77 passing, `cargo check --workspace` 0 warnings, `npm run build` green).
- [ ] Full live `npm run tauri dev` E2E walkthrough on a real repo + Git worktree (chat, edit, gated terminal, prefix/injection/safety-floor checks, artifact render, nudges, story/promote/hard-forget, compaction, cold restart).
- [ ] Final OWASP security sign-off & tag `v0.0.0.1`.

---

## Post-MVP Capabilities Completed (`v0.0.0.2` — Waves 1–4)

- **Host Hardening & Web Fetch (`feat/web-fetch-permissions`, Migration `002`):** Unified model selection, pure-Rust AES-256-GCM/Argon2id fallback vault, and HTTPS-only DNS-pinned `web_fetch` + `web_search`.
- **Chronological Brain & `/session-open` (`feat/chronological-brain-artifacts`, Migration `003`):** Symmetric `.crustagent/` homes (`T12`), per-session story/transcripts/sidecars, and `ReconstructionLocked` state machine.
- **Wave 1 (`feat/wave1-governance`, Migration `004`):** Cascading Hooks (`T13`, `T15`, `T16`), `Auto / Manual` Classifier + 4-option `PermissionGateCard`, First-Person Framing, Push Artifacts.
- **Wave 2 (`feat/wave2-slash-customizations`, Migration `005`):** `/goal`, `/cancel-goal`, `/plan` (`T14`, `T17`), `/compact`, `workflows/*.md`, `glob`/`@rule:`/`@[label](path)` rules, `plugins/`, and `CustomizationsTab`.
- **Waves 3–4 (`feat/wave3-visual-shell`, `feat/wave4-workbench-views`):** Nested `Projects > Chats` sidebar, `PanelTopBar` (`Overview | Review | Terminal | Brain` + `⇄`), `OverviewView`, safe `ReviewView` (`T18`), and live `TerminalView`.


---

## Future Backlog (Post-`v0.0.0.1`)

- *(Empty — parked ideas outside MVP scope will be recorded here.)*
