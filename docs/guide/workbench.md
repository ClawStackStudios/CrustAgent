# The 3-Pane Workbench & Brain UI

CrustAgent's interface is engineered for **cognitive clarity**: dark obsidian surfaces (`#0d1117` / `#131820`), hairline borders (`#262c36`), pillbox controls, and progressive disclosure so you spend mental energy on your code rather than deciphering chrome.

---

## 1. Left Sidebar & Collapsible Icon Rail

- **52px Icon Rail (`LeftSidebarRail`):** Collapse the full sidebar into a slim vertical rail with hover-peek access when you want maximum width for code and diffs.
- **Projects & Git Worktrees (`ProjectTree`):** Group conversations under each registered workspace. Git worktrees are detected and displayed as first-class workspaces with their own branch and boundary isolation.
- **Active ↔ Archived Switcher (`useArchiveStore`):**
  - Archiving a conversation moves it cleanly out of your active list (with an instant **Undo** bar).
  - Switch the sidebar to **Archived** to inspect archived threads in place—archived chats open in read-only mode with a **`Restore chat to continue conversation`** bar right in the composer.
  - **Delete Permanently** removes the conversation from disk.
- **3-Dot Portal Context Menu:** Available on every conversation row and in the center header—rename, copy conversation name, copy exact conversation ID, archive, or delete permanently (portaled to `document.body` so it never clips inside scrollable lists).

---

## 2. Center Pane — Conversation & Control Surface

### Streaming Messages & Code
- **Seamless Thinking Blocks (`ThinkingAccordion`):** Reasoning traces collapse cleanly inline without feeling disjointed from the main reply.
- **Pillbox Code Blocks (`CodeBlock`):** Syntax-highlighted (`highlight.js` obsidian tokens), one-click copy, line-wrap toggle, and auto-collapse for long blocks, plus one-click TSV copy on Markdown tables.
- **Tool Outcome Chips (`ToolExpandedView`):** Compact `toolSummary` / `toolAction` rows that expand to show exact command output and clickable `path:line` links.
- **Transactional Conversation Forking:** Fork a conversation cleanly from any message to explore an alternative design without losing your main thread.

### TipTap Rich Markdown Composer (`ComposerDock`)
- **Live Markdown Formatting:** Headings (`#`), bullet/numbered lists, blockquotes, and inline code format smoothly as you type.
- **Full-Screen Editor Mode:** Click the expand button in the top-left of the composer to draft long prompts safely without accidentally sending on `Enter` (`Esc` exits).
- **Slash & Rule Menus:** Type `/` for the 4-tier command menu (`Built-in`, `Workflow`, `Skill`) or `@rule:<name>` to pull in a manual rule for that turn.
- **Model & Reasoning Effort Selector:** Switch chat models or reasoning effort (`Auto`, `Off`, `Low`, `Med`, `High`) inline.
- **Clickable `CoreBudgetPill`:** Shows live context window usage (`% · Xk/Yk`) and opens a popover showing active global identity files (`n/4`), per-file character bars, estimated tokens, and a shortcut to **Settings → Identity & Profile**.

### Inline Interactive Cards
- **`PermissionGateCard`:** 4-option inline approval right inside the chat stream (no jarring modal dialogs).
- **`AskQuestionCard`:** Structured multiple-choice clarification when the agent hits ambiguity or a phase boundary.
- **`ArtifactPushCard`:** Direct cards for `task_list.md`, `walkthrough.md`, and `PLAN.md` (with a **Proceed** button when `/plan` or `/distill` is awaiting your green light).

---

## 3. Floating Right Side Panel

The right panel opens as a sleek floating sheet (collapsible, dockable left/right, clamped up to `80vw`) with dedicated tabs:

| Tab | What It Shows |
| :--- | :--- |
| **Overview** | Active session status, live hooks (`SessionHooksSection`), background tasks, active skills, and quick jump to the Brain. |
| **Review** | Live, safe read-only **Git Diff** of your workspace (`git_diff.rs`) plus agent-tracked edits (`agent_edits.json`). |
| **Files** | Read-only 2-column **Workspace File Browser** (`WorkspaceFilesView`) to inspect repo files alongside chat without leaving the app. |
| **Terminal** | Real interactive **PTY Terminal** (`xterm.js` + `portable-pty`) with direct user command input (bypassing agent gates while keeping secret redaction) plus async background task logs and Kill controls. |
| **Artifacts** | Sanitized Markdown renderer (GFM, Mermaid diagrams, syntax-highlighted code) with **per-line `+` review comments** (`ArtifactLineReview`) that attach directly to your next chat message. |
| **Brain** | Interactive **Anatomical Lateral Brain SVG** (`BrainNodeMap`) opening into a centered **Dream-Cloud** modal. |

---

## 4. The Anatomical Brain & Memory River

Clicking any of the three regions on the lateral brain SVG opens the centered **Dream-Cloud** modal (`max-w-3xl`, `78vh`, `backdrop-blur-xl`), each styled with its own atmosphere:

- **Hippocampus (Memory River — Twilight):** Split-pane chronological timeline letting you switch cleanly between **This Session** (`story.md`), **Project Story** (`myStory.md`), and raw **Entries** with instant client-side search.
- **Neocortex (Long-Term — Emerald):** Clean 2-column grid of your global promoted habits and invariants (`global/promoted.md`) with promote/forget controls.
- **REM · Dream (Lavender Aurora):** Cross-conversation Dreamer reports surfacing recurring patterns and cleanup proposals for your explicit approval.
