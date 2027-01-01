# The 3-Pane Workbench & Brain UI

CrustAgent's interface is engineered around **cognitive clarity**: dark obsidian surfaces (`#0d1117` / `#131820`), crisp hairline borders (`#262c36`), pillbox controls, and progressive disclosure so your attention stays on your codebase rather than fighting UI chrome.

---

## 1. Left Sidebar & Collapsible 52px Icon Rail

- **52px Icon Rail (`LeftSidebarRail`):** Collapse the sidebar (`Ctrl+B` / `Cmd+B`) into a compact vertical rail with hover-peek access, quick-launch icons for **Automations** (clock icon), **Settings**, **Permissions**, and **OpenRouter**, when you want maximum horizontal room for code and diffs.
- **Projects & First-Class Git Worktrees (`ProjectTree`):** Conversations nest cleanly under their registered workspace. Git worktrees (`.git` pointer files) are detected automatically and treated as isolated workspaces with their own branch badge and filesystem boundary.
- **Active ↔ Archived Switcher (`useArchiveStore`):**
  - Clicking **Archive** on any chat moves it out of your active project tree with an instant **Undo** toast (`ArchiveUndoBar`).
  - Toggle the sidebar header between **Active** and **Archived** anytime—archived conversations keep their project grouping and open in **read-only inspection mode**, swapping the composer for a one-click **`Restore chat to continue conversation`** bar.
  - **Delete Permanently** removes the conversation record and on-disk session directory completely.
- **3-Dot Portal Context Menu (`ProjectTreeChatRow` & `CenterHeader`):** Available both on sidebar rows and in the active chat header—**Rename Conversation**, **Copy Conversation Name**, **Copy Conversation ID**, **Archive / Restore**, and **Delete Permanently** (rendered via `createPortal(..., document.body)` with viewport flip-up clamping so scrollable lists never clip it).

---

## 2. Center Pane — Streaming Conversation & Control Surface

### Status Banners & Header Controls
- **`CenterHeader`:** Displays the active workspace/branch, conversation title, 3-dot context menu, **`FilesChangedPill`** (quick jump to agent-modified files in the Review diff view), and Right Panel toggle.
- **Mode Lock Banners:** Clear top banners appear automatically during active **`/goal`** runs (`GoalStatusBanner` with continuation counter & Stop control) or **`/session-open`** backward reconstruction (`ReconstructionBanner`).

### Streaming Messages, Thinking & Code
- **Integrated Thinking Blocks (`ThinkingAccordion`):** Reasoning traces stream smoothly inline and collapse cleanly without visual jumpiness.
- **Live Step Checklists (`StepChecklistCard`):** Renders ordered step progress (`pending`, `in_progress`, `done`, `skipped`, `failed`) updated live via `update_steps` (and reused for Background Dreamer progress).
- **Pillbox Code Blocks & Tables (`CodeBlock` / `MarkdownView`):** Obsidian syntax highlighting, recursive plain-text **Copy**, line-wrap toggle, long-block collapse, and one-click **TSV Copy** on GFM tables.
- **Tool Activity & Clickable `path:line` Links (`TurnActivityAccordion` / `ToolExpandedView`):** Compact `toolSummary` chips expand to show full redacted command output; clicking any workspace `path:line` reference opens that file directly in the Right Panel preview (`useFilePreviewStore`).
- **Message Actions & Transactional Forking (`MessageTurn`):** Copy any user or assistant turn, or click **Fork** to branch a brand-new conversation from that exact point in history (`repo_chat_fork.rs`) without disturbing the original thread.

### TipTap Live-Markdown Composer (`ComposerDock` & `RichMarkdownInput`)
- **Real-Time Markdown Formatting:** Headings (`#`), bullet and numbered lists (with automatic list continuation), blockquotes, and code spans render cleanly as you type.
- **Full-Screen Editor Mode:** Click the expand icon in the top-left of the composer to open a distraction-free full-screen Markdown editor where `Enter` inserts newlines safely without sending (`Esc` closes).
- **Slash & Rule Autocomplete (`ComposerSlashMenu`):** Type `/` to browse Built-in modes, Workflows, and Skills, or `@rule:<stem>` to attach a manual rule for that turn.
- **Inline Model & Reasoning Selector + `CoreBudgetPill`:** Switch the **global** active model or the **per-conversation** reasoning effort (`Auto`, `Off`, `Low` default, `Med`, `High`) inline, and click the **`CoreBudgetPill`** (`% · Xk/Yk`) to inspect active global identity files (`n/4`), per-file character meters, and token usage.

### Inline Human-in-the-Loop Cards
- **`PermissionGateCard`:** 4-option inline approval with single-key shortcuts (`1`–`4`)—no focus-stealing modal popups.
- **`AskQuestionCard`:** Structured 1–5 question multiple-choice cards (single- or multi-select plus free-text write-in) when the agent needs a design decision.
- **`ArtifactPushCard`:** Inline cards whenever the agent creates or updates `PLAN.md`, `task_list.md`, or `walkthrough.md`, including a **Proceed** button when `/plan` or `/distill` awaits approval.

---

## 3. Floating Right Side Panel (`RightPanel` & `PanelTopBar`)

The side panel opens as a resizable floating sheet (drag the `4px` pointer-capture gutter up to `80vw`, click the **`Maximize2`** expand toggle, or click **`ArrowLeftRight`** to dock the panel on the **left or right** side of the window).

`PanelTopBar` combines **5 permanent mode pills** with **dynamic per-conversation artifact tabs**:

| View / Tab | What It Provides |
| :--- | :--- |
| **Overview** | Active session telemetry: live lifecycle hooks (`SessionHooksSection`), running background tasks & persistent shells (`SessionTerminalsAndSkills`), active skills, and Brain summary. |
| **Review** | Safe read-only **Git Diff** (`git_diff.rs` with external diff/fsmonitor hooks disabled + `256 KiB` cap) alongside latest agent file edits (`agent_edits.json`). |
| **Files** | Read-only 2-column **Workspace File Browser** (`WorkspaceFilesView`) supporting line-highlighted jumps from clickable `path:line` chat links. |
| **Terminal** | Full interactive **PTY Terminal** (`xterm.js` + `portable-pty`) with direct user shell access (bypasses agent permission gates while keeping secret redaction) + inner rail (`TerminalSidebar`) for background task logs and Kill controls. |
| **Brain** | Interactive **Anatomical Lateral Brain SVG** (`BrainNodeMap`) opening into the centered **Dream-Cloud** modal (`DreamCloudDrawer`). |
| **Open Artifact Tabs** *(dynamic)* | Scrollable, closable document tabs for each conversation's open Markdown artifacts (`PLAN.md`, `task_list.md`, `walkthrough.md`), rendered with GFM, Mermaid diagrams, and **per-line `+` review comments** (`ArtifactLineReview`) that queue straight into your next chat turn. |

---

## 4. The Anatomical Brain & Memory River

Clicking (or pressing `Enter`/`Space` on) any of the three regions of the lateral brain SVG opens the portaled **Dream-Cloud** modal (`max-w-3xl`, `78vh`, `Esc` to close), giving each memory system its own visual atmosphere (`brainVibes.ts`):

- **Hippocampus — Memory River (Twilight):** Split-pane chronological timeline (`MemoryRiver.tsx`) switching smoothly between **This Session** (`story.md`), **Project Story** (`myStory.md`), and structured **Entries** with instant search filtering.
- **Neocortex — Long-Term Habits (Emerald):** Crisp 2-column grid of cross-project invariants and preferences (`global/promoted.md`) with promote and forget controls.
- **REM · Dream — Consolidation (Lavender Aurora):** Offline cross-conversation Dreamer reports (`DreamTabView`) where you can review and approve proposed promotions, merges, forgets, or command whitelist rules.

---

## 5. Keyboard Shortcuts Reference

| Shortcut | Scope | Action |
| :--- | :--- | :--- |
| **`Ctrl+B`** / **`Cmd+B`** | Global (including inside PTY Terminal) | Collapse / expand Left Sidebar (`52px` icon rail) |
| **`Ctrl+\`** / **`Cmd+\`** | Global (including inside PTY Terminal) | Open / close Floating Right Panel |
| **`Ctrl+,`** / **`Cmd+,`** | Global | Open **Settings** modal |
| **`Ctrl+N`** / **`Cmd+N`** | Global | Start a **New Chat** in the active workspace |
| **`Ctrl+.`** / **`Cmd+.`** | Global | **Stop / Cancel** the active streaming turn & child command |
| **`Enter`** / **`Shift+Enter`** | Chat Composer (Normal) | Send message / Insert newline (auto-continues Markdown lists) |
| **`Esc`** | Full-Screen Composer / Modals / Menus | Exit full-screen composer, Dream-Cloud modal, or context menu |
| **`1`** | Inline `PermissionGateCard` | **Allow Once** |
| **`2`** | Inline `PermissionGateCard` | **Deny** |
| **`3`** *(then `1` / `2` / `Esc`)* | Inline `PermissionGateCard` | Open **Save Whitelist** menu (`1` Always Allow Rule, `2` Allow for Session) |
| **`4`** | Inline `PermissionGateCard` | Focus **"Or something else?"** steering / custom-rule input |
