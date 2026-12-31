# CrustAgent — INTENT.md

> [!NOTE]
> **Founding `v0.0.0.1` Product Specification:** This document records CrustAgent's initial MVP thesis and baseline invariants. For current shipped behavior (2-mode `Default`/`Turbo` permission matrix, zero-embedding FTS5 memory graph, KV-cache frozen prefix, Global Identity & `/interview`, Automations, and Hooks/Plugins), see the VitePress manual in [`docs/`](./docs/index.md), [ARCHITECTURE.md](./ARCHITECTURE.md), and [SECURITY.md](./SECURITY.md).

> **Core Thesis:** Build the *essential pair-programming loop* into a lean, secure, local-first desktop application—focused on the human–agent working relationship rather than feature bloat.

---

## 1. Purpose & Design Philosophy

Most agent harnesses accumulate a huge surface area of features that rarely participate in day-to-day pair programming. **CrustAgent** intentionally narrows its focus to the core loop that actually does the work:

1. A focused **3-pane workbench** (projects & chat history, streaming conversation with inline tool/permission cards, and a dedicated Markdown/artifact/brain panel).
2. A **minimal, high-leverage tool runtime** grounded in workspace files and terminal execution.
3. A **trust-boundary permission gate** with explicit Secure vs. Turbo modes, per-project external directory allowlists, and a non-negotiable safety floor.
4. A **living Brain & Story system** (`~/.crustagent/brain/`) that preserves continuity across sessions through an active trail, periodic reflection, durable promotion, and intentional forgetting.
5. **Context resilience** via automatic/manual compaction and turn-based nudges (both built-in invariants and user-defined custom nudges).
6. **First-class OpenRouter integration** built with strict OWASP key hygiene.

**Guiding Principle:** Keep the core loop tight, inspectable, and rock-solid before expanding outward.

---

## 2. Architecture & Tech Stack

**Form Factor:** Native desktop application built with **Tauri 2.0**.

- **Backend (Rust):** Owns everything sensitive and stateful—agent loop, OpenRouter HTTP/SSE streaming client, tool execution, filesystem boundary enforcement, terminal process management, permission gate engine, SQLite persistence, compaction/nudge scheduler, and OS keyring access.
- **Frontend (React + TypeScript + Vite + Tailwind CSS):** Runs inside Tauri 2.0's native OS WebView (no bundled Chromium/Node). Strictly a presentation and user-intent layer communicating with Rust via typed Tauri IPC commands and events.

```mermaid
flowchart LR
    subgraph UI["Tauri 2.0 WebView (React + TS + Tailwind)"]
        direction TB
        L["Left Sidebar<br/>Projects, Worktrees &amp; Chats"]
        C["Center Pane<br/>Chat Stream, Thinking &amp; Gates"]
        R["Right Panel<br/>Artifacts &amp; Brain Inspector"]
    end

    subgraph Rust["Rust Core Backend"]
        direction TB
        LOOP["Agent Loop<br/>Context Assembly + Streaming"]
        OR["OpenRouter Client<br/>SSE + CrustAgent Attribution"]
        GATE["Permission Gate<br/>Secure / Turbo + Safety Floor"]
        TOOLS["Tool Runtime<br/>Files, Search, Terminal, Brain"]
        SUP["Loop Support<br/>Compaction &amp; Nudges"]
        DB["SQLite + ~/.crustagent/brain/"]
        KEY["OS Keyring (Backend-Only)"]
    end

    UI <-->|"Typed Tauri IPC"| LOOP
    LOOP <--> OR
    OR -.-> KEY
    LOOP -->|"Tool Call"| GATE
    GATE -.->|"Prompt User"| C
    GATE -->|"Approved"| TOOLS
    TOOLS -->|"Result"| LOOP
    SUP -.->|"Compaction / Nudges"| LOOP
    TOOLS <--> DB
    TOOLS -->|"Artifact Update"| R

    style UI fill:#1e293b,stroke:#64748b,color:#f8fafc
    style Rust fill:#0f172a,stroke:#38bdf8,color:#f8fafc
```

---

## 3. Workbench Layout (3-Pane UI)

### Left Sidebar — Projects & Conversations
- Workspace/project selector supporting local folders and **Git worktrees** cleanly (resolving `.git` worktree pointers without breaking path canonicalization or colliding workspace identities).
- Per-project conversation history (create, resume, rename, delete, search).
- Quick access to per-project settings (Secure/Turbo override, allowed external directories) and global Settings.

### Center Pane — Conversation & Control Surface
- Streaming assistant responses with **collapsible thinking/reasoning** blocks separated from final prose.
- Structured **tool call activity cards** displaying human-readable `toolSummary` / `toolAction` labels, expandable parameters/output, and live status.
- **Inline Permission Gate cards** (Allow Once / Deny / Always Allow Prefix) that pause the agent loop until resolved.
- Context window meter (live prompt/completion tokens vs. selected model limit), compaction indicator, model switcher, Secure/Turbo mode indicator, and Stop/Cancel generation button.

### Right Side Panel — Artifacts & Brain Drawer
- Renders Markdown artifacts created during the conversation (GFM tables, syntax-highlighted code blocks, Mermaid diagrams, sanitized HTML, diffs).
- Artifact switcher for the current conversation (with copy/open actions).
- Quick-view tab for the active project's **`myStory.md`** and **Global Promoted Memory**, so the user can always inspect what the agent remembers and believes.

---

## 4. Core Agent Loop & Minimal Toolset

### The Loop
1. **Assemble Context:** System prompt + Brain instructions + Global Promoted Memory + Project `myStory.md` (or pointer/summary) + workspace metadata + active conversation messages (post-compaction checkpoint) + tool schemas + any triggered ephemeral nudge.
2. **Stream from OpenRouter:** Parse reasoning tokens, assistant text, and tool calls incrementally, emitting typed IPC events to the UI.
3. **Gate & Execute Tools:** Evaluate each tool call against the Permission Gate and workspace boundary rules. Pause on gated calls; execute approved calls in Rust; return structured tool results to the loop.
4. **Iterate:** Continue until the model finishes without tool calls, the user cancels, or a safety/step limit is hit.

### Minimal v1 Toolset
| Category | Tools | Notes |
| --- | --- | --- |
| **Read / Explore** | `view_file`, `list_dir`, `find_files`, `grep_search` | Line-numbered, chunked reads with byte/line caps to protect context. |
| **Edit** | `write_to_file`, `replace_file_content` | Targeted exact-match line-range replacement preferred over full-file rewrites. |
| **Terminal** | `run_command`, `kill_command` | Runs with workspace `cwd`, captures stdout/stderr, supports timeout & cancellation. |
| **Artifacts** | `write_artifact` | Writes Markdown artifacts into `~/.crustagent/brain/conversations/<conv-id>/artifacts/` and updates the right panel. |
| **Brain / Story** | `story_append`, `story_reflect`, `brain_promote`, `brain_forget` | First-class tools for maintaining the two-tier Brain & Story lifecycle. |

---

## 5. Permission Gate & Trust Boundaries

Every file path is **canonicalized** (resolving `..` and symlinks) before any check runs.

### Modes: Secure vs. Turbo
- Configurable globally in Settings and overridable per workspace.
- Each project/workspace can explicitly configure **Allowed External Directories** (opt-in per project). Permission rules (Secure/Turbo) apply consistently to the active workspace *and* its explicitly allowed external directories.

### Permission Matrix

| Operation | Inside Workspace (or Allowed External Dirs) | Outside Workspace & Allowed External Dirs |
| --- | --- | --- |
| **File Reads** (`view_file`, `list_dir`, `find_files`, `grep_search`) | Auto-allowed (Secure & Turbo) | **Always Gated** (must explicitly allow or add external directory) |
| **File Writes / Edits** (`write_to_file`, `replace_file_content`) | Auto-allowed (Secure & Turbo) | **Always Gated** |
| **Terminal Commands** (`run_command`) | **Secure:** Always Gated (with prefix allowlists)<br/>**Turbo:** Auto-allowed (subject to Safety Floor) | **Always Gated** |

### Prefix Auto-Allow Rules (Secure Mode)
- Approving a command can optionally add a prefix rule (e.g., `cargo test` allows `cargo test ...`).
- **Injection-aware matching:** Commands containing shell chaining, redirection escapes, or command substitutions (`&&`, `||`, `;`, `|`, `$(...)`, backticks, newlines) are **never** eligible for prefix auto-approval and always prompt explicitly.

### Hard Safety Floor (Always Enforced, Even in Turbo Mode)
- Any attempt to access paths outside the active workspace + explicitly allowed external directories is gated.
- Catastrophic command patterns (e.g., `rm -rf /`, `rm -rf ~`, `mkfs`, raw device `dd`, recursive permission destruction on root/home, fork bombs, credential store exfiltration) are **always gated/blocked**, regardless of Turbo mode.

---

## 6. The Brain System (`~/.crustagent/brain/`)

Organizes persistent state under a dedicated brain directory layout with the **Story** as the central invariant of the harness.

### On-Disk Structure
```text
~/.crustagent/
└── brain/
    ├── crustagent.db                        # SQLite: projects, chats, messages, tool runs,
    │                                        #   permission rules, nudges, compaction checkpoints,
    │                                        #   active story & promoted memory index
    ├── global/
    │   └── promoted.md                      # Tier 2: Global promoted habits, preferences & invariants
    ├── projects/
    │   └── <project-id>/
    │       └── myStory.md                   # Tier 1: Per-project active working story (present tense)
    └── conversations/
        └── <conversation-id>/
            └── artifacts/                   # Markdown artifacts rendered in the right panel
```

### Two-Tier Memory Model
1. **Tier 1 — Per-Project Working Story (`projects/<project-id>/myStory.md`):**
   - Present-tense trail of the work in that repository: what is being traced, what was verified and how, what was corrected and why, and honest open uncertainties.
   - Enables a fresh session ("the next mind") to pick up cold without losing the ground already walked.
2. **Tier 2 — Global Promoted Memory (`global/promoted.md`):**
   - Durable cross-project habits, user preferences, coding standards, and recurring lessons learned that apply everywhere and continue to be built upon.

### The Core Lifecycle: Write → Reflect → Promote → Forget
- **Write (Trail):** Embedded directly into the system prompt so the agent naturally records its path as it works.
- **Reflect:** Triggered by built-in turn nudges and pre-compaction hooks; the agent re-reads `myStory.md`, reconciles claims against current reality, and resolves or updates open uncertainties.
- **Promote:** Graduates verified, durable habits or preferences from the working trail into `global/promoted.md` (with SQLite provenance metadata: source project, timestamp, last verified). Anything worth keeping long-term lives here and gets refined over time.
- **Forget (Hard Delete):** Permanently deletes stale, contradicted, or superseded entries from the active story/promoted layer and SQLite. Because promotions already preserve what matters, forgetting is clean and final—preventing dead context from accumulating.

---

## 7. Compaction & Periodic Nudges

### Context Compaction
- Track live token counts from OpenRouter responses against the selected model's context limit.
- Trigger automatically at a threshold (default ~75–80% of context window) or manually from the UI.
- **Pre-compaction Story Flush:** Before compacting, nudge the agent to reflect, promote durable insights, and update `myStory.md` so load-bearing details survive the summary boundary.
- Summarize older turns into a structured checkpoint saved in SQLite while keeping the most recent turns verbatim. Full raw history remains stored in SQLite for UI scrollback and inspection.

### Periodic Nudges
Nudges are injected as **ephemeral system/developer reminders**—they guide the agent's next turn without permanently bloating the saved conversation transcript.

1. **Built-in Nudges (Non-Configurable Invariants):**
   - Turn/tool-step cadence reminders to update `myStory.md` during active work.
   - Periodic reflection checks to verify assumptions and reconcile the trail.
   - Pre-compaction and session-wrap prompts to reflect, promote durable insights, and hard-forget stale noise.
2. **Custom User Nudges (Configurable in Settings):**
   - Users can create, edit, enable/disable custom nudges (prompt text + cadence by turns or tool calls, scoped globally or per project).

---

## 8. OpenRouter Integration & OWASP API Key Hygiene

### OpenRouter Features
- **Application Attribution (Hardcoded):** Every API request sends hardcoded attribution headers so usage registers properly as **CrustAgent** in OpenRouter's activity/rankings panel:
  - `X-OpenRouter-Title: CrustAgent` (plus `X-Title: CrustAgent` for compatibility)
  - `HTTP-Referer: https://crustagent.app` *(required by OpenRouter as the normalized app ID for the title header to take effect)*
- **Model Management:** Fetch and cache model catalog from OpenRouter (`/api/v1/models`), displaying context length, tool-use support, and pricing, with favorites/default model selection in Settings.
- **Streaming + Reasoning:** Full SSE streaming support including OpenRouter reasoning/thinking fields and OpenAI-compatible tool calling.

### OWASP Security Controls (API Key & App Hardening)
- **OS-Native Credential Storage:** Store the OpenRouter API key in the OS credential store via Rust's `keyring` (Linux Secret Service/`libsecret`, macOS Keychain, Windows Credential Manager). Never store keys in `localStorage`, `sessionStorage`, plaintext config files, SQLite, or workspace directories.
- **Backend-Only Key Isolation:** The WebView submits the API key once via a Tauri command to store/rotate it. The raw key is **never returned** to the frontend; the UI only receives status (`configured: bool`) and a masked suffix (e.g., `sk-or-...a1b2`). All OpenRouter requests execute exclusively in Rust.
- **Secret Redaction:** Redact both the exact stored key and known OpenRouter key patterns (`sk-or-v1-...`) from all application logs, error messages, SQLite event logs, and tool outputs.
- **WebView & IPC Hardening:** Strict Tauri 2.0 capability permissions (least-privilege IPC), strict Content Security Policy (CSP), sanitized Markdown/Mermaid rendering (preventing XSS from untrusted repository files or model outputs), and enforced TLS certificate verification.
- **Memory Hygiene:** Zeroize key buffers in Rust memory when dropped (`zeroize` crate) where practical.

---

## 9. Explicit Non-Goals (v1 Scope Guardrails)

To keep v1 focused on nailing the core pair-programming loop, the following are explicitly **out of scope** for v1:
- **No MCP** (Model Context Protocol client or server).
- **No Sub-agents** or multi-agent orchestration.
- **No Browser automation** or embedded browser tooling.
- **No Cloud sync** or multi-user authentication.
- **No Plugin/extension marketplace.**

*(Note: **Git worktrees ARE supported** as first-class workspaces in v1.)*

---

## 10. Suggested Build Phases

1. **Phase 1 — Skeleton & Security Spine:** Tauri 2.0 + Rust + React/TS/Tailwind scaffold, `~/.crustagent/brain/` + SQLite schema, OWASP keyring-backed OpenRouter settings & streaming chat proof-of-life.
2. **Phase 2 — Core Tool Runtime & Permission Gate:** Canonicalized workspace boundary + allowed external directories, file read/write/search tools, `run_command` with Secure/Turbo + prefix rules + safety floor, inline UI permission cards.
3. **Phase 3 — Artifacts & 3-Pane Workbench:** Right-side Markdown/Mermaid/code/diff panel, `write_artifact`, left-sidebar project/worktree & conversation history manager.
4. **Phase 4 — Brain, Story, Nudges & Compaction:** Two-tier `myStory.md` + `global/promoted.md`, `reflect / promote / forget` (hard delete) tools, built-in + custom nudges, and token-aware context compaction.
