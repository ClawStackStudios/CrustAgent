# Top-Level System Overview ("What Makes Things Tick")

CrustAgent is a two-crate Rust workspace wrapped in a **Tauri 2.0** desktop shell with a **React 19 / TypeScript / Zustand 5** presentation layer. All security boundaries, SQLite WAL persistence, tool execution, context assembly, recurring automations, and OpenRouter SSE streaming live exclusively in Rust (`crustagent-core`).

```mermaid
flowchart TB
  subgraph UI["WebView Presentation Layer (src/ — React 19 + Zustand 5)"]
    Sidebar["Left Sidebar &amp; 52px Rail<br/>Workspaces · Active/Archived · Automations"]
    Chat["Center Pane<br/>Streaming Chat · TipTap · Inline Gates"]
    Panel["Right Floating Panel (Left/Right Dock)<br/>Overview · Review · Files · PTY · Brain · Artifacts"]
  end

  subgraph Shell["Thin Tauri IPC Shell (src-tauri/)"]
    IPC["Typed Commands &amp; Sequenced Event Channel<br/>(Zero business logic · Zero raw API keys)"]
  end

  subgraph Core["Pure Headless Rust Engine (crates/crustagent-core/)"]
    Loop["loop_engine/<br/>ReAct Loop · prefix_cache · context · compaction · nudges · compass_hook"]
    Gate["gate/ &amp; hooks/<br/>Policy · HardSafetyFloor · Prefix · Classifier · Gephyros · Hook Cascade"]
    Tools["tools/<br/>32 Built-In Tools: FS · PTY/Persistent Shell · Web · Artifacts · Brain · FTS5"]
    Brain["brain/ &amp; memory/<br/>SQLite WAL (001–010) · Bootstrap Budget · Stories · Dreamer · Automations"]
    Sec["security/ &amp; openrouter/<br/>WorkspaceBoundary · Keyring/Vault · Redactor · SSE &amp; Decisions Client"]
  end

  subgraph Local["Local Machine &amp; Network"]
    Home["~/.crustagent/<br/>Identity · agent/ · brain/crustagent.db · vault.enc"]
    Keyring["OS Keyring"]
    Repo["Active Workspace / Git Worktree"]
    OR["OpenRouter HTTPS API<br/>(/chat/completions · /models · /decisions)"]
  end

  UI <-->|"Typed IPC + Events"| Shell
  Shell <--> Core
  Loop --> Gate --> Tools
  Loop --> Brain
  Tools --> Repo
  Tools --> Sec
  Brain --> Home
  Sec --> Keyring
  Sec --> OR
```

---

## Core Architectural Pillars

### 1. Strict Headless-Core Layering
- **`crates/crustagent-core`** is 100% UI-independent Rust. Every security policy, symlink boundary, FTS5 graph query, hook cascade, and ReAct loop invariant runs cleanly under `cargo test -p crustagent-core` without linking GTK, WebKit, or a window server.
- **`src-tauri/`** is a thin Tauri 2.0 adapter (`chat_cmds.rs`, `pty_cmds.rs`, `brain_cmds.rs`, `settings_cmds.rs`) with least-privilege capabilities (`capabilities/default.json` grants **zero** WebView `fs:*`, `shell:*`, or `http:*` access).
- **`src/`** is pure React 19 + Zustand 5 presentation—it never sees raw OpenRouter API keys, never touches the filesystem directly, and never evaluates security policy on the client.

### 2. Single-Source-of-Truth Local Storage (Migrations `001`–`011`)
- **SQLite WAL (`~/.crustagent/brain/crustagent.db`, `PRAGMA foreign_keys = ON`, `PRAGMA secure_delete = ON`):**
  - Core sessions: `workspaces`, `workspace_allowed_dirs`, `conversations` (including `plan_mode`, `goal_*`, `session_mode`, `reasoning_effort`, `archived_at`), `messages`, `tool_runs`, `compaction_checkpoints`.
  - Governance & automation: `permission_rules`, `classifier_conditions`, `web_permission_rules`, `nudges`, `automations`, `automation_runs`, `dream_reports`.
  - Zero-embedding cognitive graph: `memory_nodes` (with transfer/contrast columns), `memory_edges`, and `memory_fts` (`unicode61` FTS5).
- **Plain Markdown (`0600` perms):** Human-readable stories (`story.md`, `myStory.md`), cross-project habits (`global/promoted.md`), optional global identity (`IDENTITY.md`, `SOUL.md`, `USER.md`, `TOOLS.md`), customizations (`agent/*`), and conversation artifacts—all directly inspectable in any editor.

### 3. Single Deterministic Tool Choke Point (`tools/mod.rs`)
No tool bypasses the central execution pipeline:
1. **Path Canonicalization (`WorkspaceBoundary`):** Resolves `..` and symlinks against the active workspace (or Git worktree) + opt-in `workspace_allowed_dirs`.
2. **Monotonic `PreToolUse` Hook Cascade:** `System` (immutable) → `Global` → `Workspace` (`deny > force_ask > ask > allow`), with `T15` re-validation if arguments are rewritten.
3. **Policy, Safety Floor, Web-Taint & Classifier/Compass Gate:** Evaluates `HardSafetyFloor`, Stage 1 `deny`/`allow` rules, `Default` vs. `Turbo` policy, turn-level web-taint on global memory writes, and optional Stage 2 Classifier / Pre-Stroke `Compass`.
4. **Cancellable Execution:** Runs inside a `CancellationToken` scope with process-group reaping (`setpgid`) and scrubbed child environments.
5. **Central `Redactor` & `PostToolUse` Hooks:** Strips active keys and `sk-or-v1-*` patterns before anything reaches SQLite, logs, or the UI.

### 4. Centralized Lifecycle Coordinators & Graceful Shutdown
- **`GateCoordinator`** owns active permission gates and `QuestionCoordinator` (`ask_question` cards).
- **`ActiveTerminalRegistry`** owns running `run_command` jobs, detached background tasks (`TaskRegistry` / `manage_task`), persistent shells (`PersistentShellRegistry`), and interactive user PTYs (`PtyRegistry`).
- Closing the window or clicking **Stop** invokes `graceful_shutdown()`, aborting streams and terminating child process groups cleanly with zero orphaned processes.
