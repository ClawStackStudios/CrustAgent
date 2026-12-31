# Top-Level System Overview ("What Makes Things Tick")

CrustAgent is a two-crate Rust workspace wrapped in a **Tauri 2.0** desktop shell with a **React 19 / TypeScript / Zustand 5** presentation layer. All security boundaries, SQLite persistence, tool execution, context assembly, and OpenRouter streaming live exclusively in Rust (`crustagent-core`).

```mermaid
flowchart TB
  subgraph UI["WebView Presentation Layer (src/ — React 19 + Zustand 5)"]
    Sidebar["Left Sidebar &amp; Icon Rail<br/>Workspaces · Active/Archived"]
    Chat["Center Pane<br/>Streaming Chat · TipTap · Gates"]
    Panel["Right Floating Panel<br/>Review · Files · PTY · Artifacts · Brain"]
  end

  subgraph Shell["Thin Tauri IPC Shell (src-tauri/)"]
    IPC["Typed Commands &amp; Event Channel<br/>(Zero business logic · Zero raw keys)"]
  end

  subgraph Core["Pure Rust Engine (crates/crustagent-core/)"]
    Loop["loop_engine/<br/>ReAct Loop · prefix_cache · context · compaction · nudges"]
    Gate["gate/ &amp; hooks/<br/>Policy · HardSafetyFloor · Classifier · Gephyros · Hook Cascade"]
    Tools["tools/<br/>FS · PTY/Terminal · Web · Artifacts · Brain · Memory FTS5"]
    Brain["brain/ &amp; memory/<br/>SQLite WAL · Bootstrap Budget · Stories · Dreamer · FTS5 Graph"]
    Sec["security/ &amp; openrouter/<br/>WorkspaceBoundary · Keyring/Vault · Redactor · SSE Client"]
  end

  subgraph Local["Local Machine Storage"]
    Home["~/.crustagent/<br/>Identity · agent/ · brain/crustagent.db · vault.enc"]
    Keyring["OS Keyring"]
    Repo["Active Workspace / Git Worktree"]
    OR["OpenRouter HTTPS API"]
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

## Core Design Principles Under the Hood

1. **Strict crate layering:**
   - `crates/crustagent-core` is 100% headless Rust—every security boundary, context assembler, FTS5 query, and ReAct loop invariant can be tested with `cargo test -p crustagent-core` without linking GTK or WebKit.
   - `src-tauri` is a thin IPC adapter translating Tauri commands into `crustagent-core` calls and streaming `HarnessEvent`s to the frontend.
   - `src/` is pure presentation and local UI state—it never touches raw API keys, raw filesystem paths outside IPC, or policy enforcement.
2. **Single-source-of-truth local storage:**
   - **SQLite WAL (`~/.crustagent/brain/crustagent.db`)** holds workspaces, conversations, messages, tool runs, permission rules, web rules, nudges, automations, Dreamer reports, and the **FTS5 memory graph** (`memory_nodes`, `memory_edges`, `memory_fts`).
   - **Plain Markdown files** hold human-readable stories (`story.md`, `myStory.md`), promoted habits (`global/promoted.md`), optional global identity (`IDENTITY.md`, `SOUL.md`, `USER.md`, `TOOLS.md`), and artifacts—everything is inspectable and editable in any text editor.
3. **One security choke point (`tools/mod.rs`):**
   - Every tool call passes through a single deterministic pipeline: **Path Canonicalization → System & User `PreToolUse` Hooks → Web-Taint / Policy / Safety Floor / Classifier Gate → Cancellable Execution → Secret Redaction → `PostToolUse` Hooks**.
4. **Owned lifecycles & clean shutdown:**
   - Active turns, interactive PTY sessions (`portable-pty`), persistent shells, and background tasks live inside centralized coordinators (`GateCoordinator`, `ActiveTerminalRegistry`) so `Stop` or app exit cancels and reaps child process groups cleanly.
