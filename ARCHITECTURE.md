# CrustAgent — ARCHITECTURE.md

> Technical blueprint for **CrustAgent** (`v0.0.0.1` MVP).  
> Derived from [INTENT.md](./INTENT.md) and tracked in [PROJECT.md](./PROJECT.md).

---

## 1. High-Level System Topology

CrustAgent is a native desktop application built on **Tauri 2.0**. All sensitive state, network I/O, filesystem access, terminal execution, and credential storage live strictly inside the **Rust backend**. The **React + TypeScript + Vite + Tailwind** frontend runs in the OS's native WebView and acts purely as a reactive presentation and user-intent surface over typed Tauri IPC.

```mermaid
flowchart LR
    subgraph WebView["Frontend WebView (React + TS + Tailwind)"]
        L["Left Sidebar: Projects & Chats"]
        C["Center Pane: Stream, Tools & Gates"]
        R["Right Panel: Artifacts & Brain"]
        S["Settings Modal"]
    end

    subgraph IPC["Tauri 2.0 Typed IPC + Events"]
        CMD["Commands (UI -> Rust)"]
        EVT["Event Stream (Rust -> UI)"]
    end

    subgraph Backend["Rust Core Backend (src-tauri)"]
        LOOP["loop_engine: ReAct Loop & Compaction"]
        NUDGE["nudges: Built-in + Custom Scheduler"]
        OR["openrouter: SSE Client & Model Catalog"]
        GATE["gate: Default/Turbo + Prefix + Safety Floor"]
        TOOLS["tools: File, Search, Terminal, Artifact, Brain"]
        WS["security::boundary: Canonicalizer & Worktrees"]
        SEC["security::keyring + redactor"]
        BRAIN["brain: SQLite Repo + Story/Promoted FS"]
    end

    WebView --> CMD --> Backend
    Backend --> EVT --> WebView
    LOOP <--> OR
    OR -.-> SEC
    LOOP --> NUDGE
    LOOP --> GATE
    GATE --> TOOLS
    TOOLS --> WS
    TOOLS <--> BRAIN
    LOOP <--> BRAIN

    style WebView fill:#1e293b,stroke:#64748b,color:#f8fafc
    style IPC fill:#1e1b4b,stroke:#a78bfa,color:#f8fafc
    style Backend fill:#0f172a,stroke:#38bdf8,color:#f8fafc
```

---

## 2. Repository & Module Layout

```text
CrustAgent/
├── Cargo.toml                           # Rust workspace root [crates/crustagent-core, src-tauri]
├── INTENT.md · ARCHITECTURE.md · SECURITY.md · PHILOSOPHY.md · TRAJECTORY.md · PROJECT.md
├── package.json · tsconfig.json · vite.config.ts · index.html
├── src/                                 # React 19 + TypeScript + Tailwind v4 Frontend
│   ├── main.tsx · App.tsx · index.css   # 3-Pane Workbench shell + obsidian tokens + local fonts
│   ├── lib/
│   │   ├── types.ts · ipc.ts            # Typed Tauri v2 invoke/Channel wrappers
│   │   └── streamBuffer.ts              # requestAnimationFrame 60fps SSE delta batcher
│   ├── state/                           # 4 focused Zustand stores (<400 lines each)
│   │   ├── useWorkbenchStore.ts
│   │   ├── useChatStreamStore.ts
│   │   ├── useBrainPanelStore.ts
│   │   └── useSettingsStore.ts
│   └── components/
│       ├── shared/                      # MarkdownView, MermaidBlock (strict + DOMPurify), StatusPill, ModalShell
│       ├── sidebar/                     # LeftSidebar, ProjectSettingsModal
│       ├── chat/                        # CenterPane, MessageTurn, ThinkingAccordion, ToolRunPill, PermissionGateCard, ComposerDock
│       ├── panel/                       # RightPanel, ArtifactViewer, BrainInspector
│       └── settings/                    # SettingsModal, OpenRouterTab, PermissionsTab, AllowedDirsEditor, NudgesTab
├── crates/
│   └── crustagent-core/                 # Pure-Rust Tauri-free engine (bundled SQLite + rustls + pure-Rust keyring)
│       ├── Cargo.toml
│       ├── tests/integration_core.rs    # SQLite/Brain/ReAct integration tests
│       └── src/
│           ├── lib.rs · error.rs · events.rs
│           ├── brain/                   # mod, db (Migration 001 + crash recovery), types, repo, repo_chat, repo_brain, story, story_markdown
│           ├── security/                # keyring (zeroize + 10s spawn_blocking), redactor (try_read + panic hook), boundary (component-walker + worktrees)
│           ├── openrouter/              # mod (pinned HTTPS + CrustAgent headers), models, sse (sans-I/O two-track reasoning + tool calls)
│           ├── gate/                    # mod (async oneshot coordinator), policy (.git protection), prefix (injection lexer), safety_floor
│           ├── tools/                   # mod, schemas, fs_read, fs_write (atomic), terminal (setpgid + scrubbed env), artifacts, brain_tools
│           └── loop_engine/             # mod, context, tool_batch, nudges, compaction (Story Flush + atomic cut)
└── src-tauri/                           # Thin Tauri 2.0 native desktop shell
    ├── Cargo.toml · build.rs · tauri.conf.json
    ├── capabilities/default.json        # Least-privilege ACLs (dialog:allow-open only)
    └── src/
        ├── main.rs · lib.rs             # Boot Redactor hooks + Exit CancellationToken & WAL checkpoint
        └── ipc/                         # mod (25ms coalescing TauriChannelSink), settings_cmds, workspace_cmds, chat_cmds, brain_cmds
```

---

## 3. On-Disk Brain Layout & SQLite Schema

All persistent runtime data lives outside project repositories under `~/.crustagent/brain/`:

```text
~/.crustagent/
└── brain/
    ├── crustagent.db                        # SQLite (WAL mode, foreign_keys = ON)
    ├── global/
    │   └── promoted.md                      # Tier 2: Global promoted habits & preferences
    ├── projects/
    │   └── <project-id>/
    │       └── myStory.md                   # Tier 1: Per-project active working story
    └── conversations/
        └── <conversation-id>/
            └── artifacts/                   # Markdown artifacts rendered in Right Panel
```

### Entity-Relationship Overview (`crustagent.db`)

```mermaid
erDiagram
    WORKSPACES ||--o{ WORKSPACE_ALLOWED_DIRS : permits
    WORKSPACES ||--o{ CONVERSATIONS : owns
    WORKSPACES ||--o{ PERMISSION_RULES : scopes
    WORKSPACES ||--o{ BRAIN_ENTRIES : tracks
    CONVERSATIONS ||--o{ MESSAGES : contains
    CONVERSATIONS ||--o{ TOOL_RUNS : records
    CONVERSATIONS ||--o{ COMPACTION_CHECKPOINTS : summarizes
    CONVERSATIONS ||--o{ ARTIFACTS : produces

    WORKSPACES {
        text id PK
        text name
        text root_path UNIQUE
        text git_common_dir
        boolean is_worktree
        text permission_mode
        datetime created_at
    }
    WORKSPACE_ALLOWED_DIRS {
        text id PK
        text workspace_id FK
        text canonical_path
        datetime added_at
    }
    CONVERSATIONS {
        text id PK
        text workspace_id FK
        text title
        text model_id
        datetime created_at
        datetime updated_at
    }
    MESSAGES {
        text id PK
        text conversation_id FK
        text role
        text content
        text reasoning
        integer prompt_tokens
        integer completion_tokens
        datetime created_at
    }
    TOOL_RUNS {
        text id PK
        text conversation_id FK
        text message_id FK
        text tool_name
        text tool_summary
        text args_json
        text result_json
        text gate_decision
        text status
        datetime created_at
    }
    COMPACTION_CHECKPOINTS {
        text id PK
        text conversation_id FK
        text up_to_message_id FK
        text summary_markdown
        integer token_estimate
        datetime created_at
    }
    ARTIFACTS {
        text id PK
        text conversation_id FK
        text filename
        text title
        text relative_path
        datetime updated_at
    }
    PERMISSION_RULES {
        text id PK
        text workspace_id FK
        text rule_type
        text pattern
        datetime created_at
    }
    BRAIN_ENTRIES {
        text id PK
        text tier
        text workspace_id FK
        text summary
        text source_project
        datetime created_at
        datetime last_verified_at
    }
```

Additional standalone tables:
- `custom_nudges` (`id`, `workspace_id NULLABLE`, `name`, `prompt`, `cadence_type` [`turns` | `tool_calls`], `cadence_value`, `enabled`, `created_at`)
- `app_settings` (`key PK`, `value_json`) — strictly non-secret preferences (default model, global `Default`/`Turbo` permission preset, classifier settings, compaction threshold). **API keys are never stored in SQLite.**

---

## 4. Core Agent Loop & Event Flow

```mermaid
sequenceDiagram
    actor User
    participant UI as WebView (React)
    participant Loop as Rust Agent Loop
    participant Gate as Permission Gate
    participant OR as OpenRouter SSE
    participant Tool as Tool Runtime

    User->>UI: Send prompt
    UI->>Loop: invoke("send_message", ...)
    Loop->>Loop: Assemble Context (System + Brain + History + Ephemeral Nudge)
    Loop->>OR: POST /chat/completions (stream=true, CrustAgent headers)
    loop Streaming Chunks
        OR-->>Loop: reasoning / text / tool_call delta
        Loop-->>UI: emit("stream_delta", ...)
    end
    alt Model requested Tool Call(s)
        Loop->>Gate: evaluate(tool, args, workspace_boundary)
        alt Gated (Default file edit / Unwhitelisted cmd / Outside boundary / Safety floor)
            Gate-->>UI: emit("gate_request", gate_id, summary)
            User->>UI: Allow Once / Always Allow Prefix / Deny
            UI->>Gate: invoke("resolve_gate", gate_id, decision)
        end
        alt Approved
            Gate->>Tool: execute(args)
            Tool-->>Loop: redacted tool result
            Loop-->>UI: emit("tool_result", ...)
            Loop->>OR: Continue turn with tool result
        else Denied
            Gate-->>Loop: Denial message as tool result
            Loop->>OR: Continue turn so model adapts
        end
    else Final Text Turn
        Loop->>Loop: Persist turn & check Compaction threshold
        Loop-->>UI: emit("turn_complete", usage)
    end
```

### Cancellation Semantics
Every active turn owns a `tokio_util::sync::CancellationToken`. Triggering `cancel_turn` aborts the in-flight OpenRouter HTTP stream, cancels any pending Permission Gate oneshot, kills any active child process in `run_command`, and cleanly persists partial state.

---

## 5. Trust Boundaries & Permission Gate Design

### Path Canonicalization & Git Worktrees (`security/boundary.rs`)
1. Normalize requested paths against the active workspace `root_path`.
2. Canonicalize existing ancestors via `std::fs::canonicalize` (resolving all symlinks and `..` segments), then re-append any not-yet-created leaf filename for `write_to_file`.
3. Check containment against:
   - Active workspace canonical root -> `InsideWorkspace`
   - Any canonical entry in `workspace_allowed_dirs` -> `InsideAllowedExternal`
   - Otherwise -> `OutsideBoundary`
4. **Git Worktree Resolution:** When opening a folder containing a `.git` *file* (`gitdir: <path>`), record both the worktree root (`root_path`) and the shared repository common dir (`git_common_dir`) so worktrees remain distinct, first-class workspaces without colliding IDs or breaking path canonicalization.

### Policy Matrix (`gate/policy.rs`)
- **File reads** (`view_file`, `list_dir`, `find_files`, `grep_search`) and **artifacts** (`write_artifact`) inside `InsideWorkspace` or `InsideAllowedExternal`: auto-allowed in both **Default** (`secure`) and **Turbo**.
- **File writes / edits** (`write_to_file`, `replace_file_content`, `multi_replace_file_content`) inside `InsideWorkspace` or `InsideAllowedExternal`:
  - **Default (`secure`) mode:** gated (`GateReason::SecureWrite`) unless matched by a saved Stage 1 allow rule or session whitelist.
  - **Turbo mode:** auto-allowed (except `.git/**` internals and Stage 1 `deny` rules, which remain enforced).
- **Protected `.git/**` internals & `<workspace>/.crustagent/**` customizations:** `.git/**` writes are always gated in both modes (`ProtectedGitInternal`, `allow_prefix = false`); `.crustagent/**` writes gate in Default mode (`ProtectedCustomization`).
- **Any operation (including reads)** targeting `OutsideBoundary`: **always gated**.
- **`run_command`**:
  - **Default & Turbo modes:** **always gated unless matched by an injection-guarded saved prefix rule** or session whitelist, and always subject to Stage 1 `deny` rules and the Hard Safety Floor.
- **Turn-level Web-Taint Guard (`tools/mod.rs`):** If `web_fetch` or `web_search` succeeded in the active turn, writes to `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` (`brain_core_file`) or `global/promoted.md` (`brain_promote`) force an explicit user confirmation gate in both modes.

### Injection-Aware Prefix Matching (`gate/prefix.rs`)
Before checking a command against saved prefix rules, reject auto-approval immediately if the command contains any shell composition or substitution tokens:
- `&&`, `||`, `;`, `|`, `$(`, `` ` ``, `\n`, `\r`, or subshell/redirection escapes targeting outside paths.
Only clean single-command invocations matching a saved prefix token boundary (e.g., `cargo test` matching `cargo test --lib`) auto-approve.

### Hard Safety Floor (`gate/safety_floor.rs`)
Evaluated **before** Default/Turbo mode and **never** bypassed:
- Catastrophic filesystem/device patterns (`rm -rf /`, `rm -rf ~`, `rm -rf $HOME`, `mkfs.*`, `dd of=/dev/...`, `chmod -R 777 /`, fork bombs).
- Commands explicitly referencing paths outside the workspace + allowed external directories.

---

## 6. Two-Tier Brain, Periodic Nudges & Compaction

### Two-Tier Brain (`brain/story.rs` & `tools/brain_tools.rs`)
- **System Prompt Integration:** Every conversation opens with concise instructions explaining the trail habit (`myStory.md`) and global promoted habits (`global/promoted.md`), injecting Tier 2 (`promoted.md`) and the active project's Tier 1 (`myStory.md`) into context.
- **First-Class Brain Tools:**
  - `story_append`: Appends timestamped, present-tense trail notes to `projects/<project-id>/myStory.md`.
  - `story_reflect`: Reads and reconciles `myStory.md` against verified state, closing resolved threads.
  - `brain_promote`: Adds or refines a durable cross-project entry in `global/promoted.md` and indexes provenance in `brain_entries`.
  - `brain_forget`: **Hard deletes** the specified stale/superseded entry from `myStory.md` or `global/promoted.md` and deletes its row from `brain_entries` in SQLite.

### Ephemeral Periodic Nudges (`loop_engine/nudges.rs`)
- Track per-conversation `turn_count` and `tool_call_count`.
- When a built-in invariant cadence or enabled custom nudge fires, inject it as an **ephemeral developer/system message** into the outbound OpenRouter request payload only—never persisted as a user chat bubble.
- Built-in non-configurable nudges cover:
  1. Periodic trail update (`story_append`) during active multi-step work.
  2. Periodic reflection (`story_reflect`) to verify assumptions and reconcile `myStory.md`.
  3. Pre-compaction / wrap-up nudge to reflect, promote durable habits (`brain_promote`), and hard-forget stale noise (`brain_forget`).

### Token-Aware Compaction (`loop_engine/compaction.rs`)
- Compare latest `prompt_tokens + completion_tokens` from OpenRouter against the selected model's `context_length`.
- When usage crosses the threshold (default `75%`–`80%`) or the user clicks **Compact Now**:
  1. Run a **Pre-Compaction Story Flush** turn nudging the agent to update `myStory.md` / promote / forget.
  2. Summarize messages prior to the last $K$ recent turns into a structured checkpoint (`compaction_checkpoints`).
  3. Subsequent LLM calls assemble `[System + Brain + Latest Checkpoint + Recent Turns]`, while the full raw `messages` table remains intact for UI scrollback.

---

## 7. OWASP Security & OpenRouter Hygiene

| Control | Implementation |
| :--- | :--- |
| **Credential Storage** | Rust `keyring` crate (Linux Secret Service/`libsecret`, macOS Keychain, Windows Credential Manager). Never stored in `localStorage`, `sessionStorage`, SQLite, or config files. |
| **Backend-Only Key Isolation** | Key crosses IPC once on save (`set_api_key`) and never returns to WebView. UI receives only `{ configured: bool, masked_tail: Option<String> }`. |
| **Memory Hygiene** | API key strings wrapped in `zeroize::Zeroizing<String>` inside Rust so key material is wiped on drop. |
| **Secret Redaction** | Central `redactor` strips both the exact active key and `sk-or-v1-[A-Za-z0-9_-]+` patterns from logs, panic hooks, error payloads, SQLite tool outputs, and terminal stdout/stderr. |
| **OpenRouter Attribution** | Hardcoded headers on every request: `X-OpenRouter-Title: CrustAgent`, `X-Title: CrustAgent`, `HTTP-Referer: https://crustagent.app`. |
| **WebView & Markdown XSS** | Strict Tauri 2.0 CSP (`default-src 'self'`), least-privilege capabilities, and sanitized Markdown/Mermaid rendering (no raw HTML execution). |
| **Transport Security** | System TLS verification enforced via `reqwest`; no insecure cert bypasses. |

---

## 8. Three-Tier Workbench & Governance Extensions (Migrations `002`–`005`)

- **Migrations `002`–`005`:** `web_permission_rules` (`002`), `session_mode` / `session_intent` / `artifact_refs_json` (`003`), `classifier_conditions` / `workspaces.hooks_trusted` / `artifacts.artifact_kind` / `artifacts.push_to_user` (`004`), and `goal_status` / `goal_prompt` / `goal_continuations` / `goal_started_at` / `plan_mode` (`005`).
- **Governance & Classifier (`hooks/`, `gate/classifier.rs`):** Two-layer `System → Global → Workspace` hook cascade across `SessionStart`, `PreInvocation`, `PreToolUse`, `PostToolUse`, and `Stop`, paired with `0ms` Stage 1 + orthogonal `Auto / Manual` Stage 2 Classifier and 4-option `PermissionGateCard` (including in-memory session whitelists and `"Or something else?"` steering).
- **Slash Commands, Workflows, Rules & Plugins (`loop_engine/goal_loop.rs`, `session_lock.rs`, `brain/{workflows,plugins,customizations}.rs`):** `/interview`, `/goal`, `/cancel-goal`, `/plan`, `/distill`, `/session-open`, `/compact`, `/dream`, 4-tier `/` router (`Built-in > Workflow > Skill > Plain`), `workflows/*.md` subordinated to `Default / Turbo`, `glob`/`model_decision`/`@rule:`/`@[label](path)` rules in the KV-cache-safe dynamic tail, and local `plugins/<name>/` (`plugin.json` + `~/.crustagent/config.json`, plugin hooks isolated unless `allow_hooks: true`).
- **3-Pane Visual Workbench (`ProjectTree.tsx`, `PanelTopBar.tsx`, `Overview/Review/TerminalView.tsx`):** Nested `Projects > Chats` sidebar with live status dots, conversation-scoped `useBrainPanelStore`, `[Overview | Review | Terminal | Brain] | [Artifact Tabs] | [⇄ ⤢ ✕]`, and safe read-only `tools/git_diff.rs` (`T18`).

---

## 9. Cohesive Memory, Global Identity & KV-Cache Context Synthesis (Migrations `006`–`011`)

- **Migrations `006`–`011`:** Automations & runs, cross-conversation Dreamer reports, SQLite graph + FTS5 memory engine (`008`: `memory_nodes`, `memory_edges`, `memory_fts`), transfer/contrast columns (`009`: `relational_signature`, `contrast_*`, `mapping_note`), non-destructive conversation archiving (`010`: `conversations.archived_at`), and per-conversation reasoning effort (`011`: `conversations.reasoning_effort`, default `'low'`).
- **Global Home Layout (`brain/mod.rs`):** Global customization directories live under `~/.crustagent/agent/{rules,skills,plugins,workflows,hooks,plugin-data}/`; per-conversation brains live under `~/.crustagent/brain/conversations/<id>/`. Optional global operating identity files (`~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md`, sibling to `CRUSTAGENT.md`) are global-only, never created on boot, officially initialized by `/interview`, and passively loaded at `CRUSTAGENT.md` authority level whenever any subset exists.
- **Budgeting & Frozen KV-Cache Prefix (`brain/bootstrap_budget.rs`, `loop_engine/prefix_cache.rs`):**
  - UTF-8 `char_indices()`-safe `75/25` head-tail trimming with caps: `IDENTITY.md ≤ 1,000`, `SOUL.md ≤ 2,000`, `USER.md ≤ 4,000` (fixed), `TOOLS.md ≤ 2,000`, `promoted.md ≤ 3,200`, `myStory.md` digest `≤ 2,800`, and labels-only `## Indexed Memory` `≤ 1,500` chars.
  - `ConversationContextCache` (hosted inside `LoopEngine`) freezes `messages[0]` per `(conversation_id, checkpoint_id, model_id, permission_mode, session_mode, plan_locked, core_files_fingerprint)` epoch so mid-session `story_append` / `write_artifact` calls never bust KV prompt caching.
  - Live `story.md` Compact Orbit (`Goal` + `Open Threads` + last `3` beats) and `active_artifacts` move into the `<ADDITIONAL_METADATA>` turn tail, delta-deduped by hash so unchanged steps emit `0` duplicate tokens.
- **Zero-Embedding Recall & Conscience (`tools/memory_tools.rs`, `tools/core_file_tools.rs`, `gate/gephyros*.rs`):**
  - `memory_search` (FTS5 BM25 × `state_gain` × `(1 + ln_1p(weight))`, excluding `silent` nodes) and `memory_get` (full provenance + `shaped_*` + `contrast_*`).
  - Shared labels-only `render_memory_index()` feeds both `messages[0]` and `build_conscience_prompt_with_memory()` for scar-grounded Gephyros slow-lane Socratic nudges.
  - `brain_core_file` provides enum-restricted (`IDENTITY.md | SOUL.md | USER.md | TOOLS.md`) `0600` read/write access without weakening `WorkspaceBoundary`.
- **Workbench & Brain UI (`0.0.0-alpha.1`):** Collapsible `LeftSidebarRail`, Active ↔ Archived sidebar filter (`useArchiveStore`) + `ArchiveUndoBar` + read-only Restore bar, transactional `fork_conversation`, TipTap `RichMarkdownInput` + full-screen editor, `WorkspaceFilesView`, anatomical `BrainNodeMap` → portal `DreamCloudDrawer` → split-pane `MemoryRiver`, `IdentityProfileTab`, `CoreBudgetPill`, and optional `FirstRunCard`.


