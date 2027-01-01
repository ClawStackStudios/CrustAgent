# Built-In 32-Tool Reference & Mode Locks

CrustAgent exposes a focused, high-leverage suite of **32 built-in tools** (`crates/crustagent-core/src/tools/schemas.rs`). Instead of relying on polite prompt instructions to stop the model from editing files during `/plan` or `/session-open`, CrustAgent **strips locked tools from the outbound schema AND blocks them in immutable `System` `PreToolUse` hooks**.

---

## 1. Mode-Lock Availability Summary

| Schema Mode | When Active | Tools Exposed | What Is Locked Out |
| :--- | :--- | :---: | :--- |
| **`Normal`** | Standard pair-programming & `/goal` turns | **`32`** | None (governed by `Default` vs. `Turbo` gate policy) |
| **`PlanLocked`** | Active `/plan` or `/distill` before you click **Proceed** | **`24`** | Workspace file writes (`write_to_file`, `replace_*`), `run_command`, `kill_command`, `manage_task`, `schedule`, `brain_enter_reconstruction`, and `brain_core_file(write)` |
| **`ReconstructionLocked`** | Active `/session-open` backward context walk | **`14`** | All workspace file writes, all terminal/task/schedule tools, `write_artifact`, `web_fetch`/`web_search`, `ask_question`, `update_steps`, all `story_*`/`brain_promote`/`brain_forget` writes, and `brain_core_file(write)` |
| **`GlobalMeta`** | Dedicated workspace-less **Global Session** (`~/.crustagent/global/`) | **`18`** | All workspace filesystem reads/writes (`view_file`, `list_dir`, `find_files`, `grep_search`, `write_to_file`, `replace_*`), `run_command`, `kill_command`, `manage_task`, `schedule`, and `web_fetch`/`web_search`. Enables cross-project read-only history/story/transcript/artifact access and requires explicit confirmation on `brain_core_file(write)` / `brain_promote`. |

---

## 2. Complete 32-Tool Catalog

### A. Workspace Inspection (`4` tools — Available in All 3 Modes)

| Tool | Purpose & Key Parameters | Gate Policy |
| :--- | :--- | :--- |
| **`view_file`** | Read UTF-8 files with 1-indexed line numbers (`start_line`, `end_line`, capped at `800` lines / `46 KiB`) or paginate minified/long lines via `byte_offset`. | Auto-allow inside workspace & Allowed External Dirs; prompts outside |
| **`list_dir`** | Non-recursive directory listing (`dirs` first, `limit` default `200`, max `500`). | Auto-allow inside boundary; prompts outside |
| **`find_files`** | `.gitignore`-aware filename/glob search (`pattern`, skips `.git`, max `500`). | Auto-allow inside boundary; prompts outside |
| **`grep_search`** | `.gitignore`-aware literal or regex content search (`query`, `is_regex`, `include_glob`, `context_lines` `0–5`, max `300` matches). | Auto-allow inside boundary; prompts outside |

---

### B. Atomic Workspace Edits (`3` tools — `Normal` Mode Only)

| Tool | Purpose & Key Parameters | Gate Policy |
| :--- | :--- | :--- |
| **`write_to_file`** | Create a new file (auto-creating parent directories) or atomically overwrite when `overwrite: true`. | **Default:** Prompt (`SecureWrite`) · **Turbo:** Auto-allow *(always prompts on `.git/**`; hard-denies `~/.crustagent/**`)* |
| **`replace_file_content`** | Replace an exact substring inside a 1-indexed `start_line..=end_line` window while preserving `CRLF` / `LF` line endings (`allow_multiple` optional). | **Default:** Prompt · **Turbo:** Auto-allow |
| **`multi_replace_file_content`** | Atomically apply up to `50` non-overlapping replacement `chunks` in one file—all-or-nothing rollback if any chunk misses. | **Default:** Prompt · **Turbo:** Auto-allow |

---

### C. Terminal, Persistent Shells & Background Tasks (`3` tools — `Normal` Mode Only)

| Tool | Purpose & Key Parameters | Gate Policy |
| :--- | :--- | :--- |
| **`run_command`** | Execute a shell command inside a scrubbed environment (`command`, `cwd`, `timeout_secs` `120s` default / `600s` max, `wait_ms`, `is_daemon`, `run_persistent`, `terminal_id`). | **Default & Turbo:** Prompts unless matched by an injection-guarded saved prefix rule or session whitelist; always subject to `HardSafetyFloor` & Stage 1 `deny` |
| **`kill_command`** | Terminate a running session-owned command by `command_id` (`setpgid` process-group kill). | Auto-allow (session-scoped) |
| **`manage_task`** | `list`, inspect `status` + recent redacted logs, or `kill` detached background tasks owned by the conversation (`task_id`). | Auto-allow (session-scoped) |

#### Nuance: Persistent Shells & `$0` Background Task Delivery
- **Persistent Shells (`run_persistent: true`):** Standard `run_command` calls spawn isolated subshells. Passing `run_persistent: true` allocates (or reuses via `terminal_id`) a persistent shell inside `PersistentShellRegistry` that preserves `cwd` (`cd`) and exported environment variables across tool calls—while scoping `GIT_CONFIG_*` commit-attribution trailers cleanly via `export`/`unset` so directory state never breaks.
- **Detached Background Tasks (`wait_ms` & `is_daemon`):** Passing `wait_ms` (`0–10000`) lets long builds or dev servers run asynchronously if they don't finish within the wait window, returning a `task_id` immediately and streaming live output to **Right Panel → Terminal**.
- **`$0` Surprise-Spend Completion Policy:** When a background task finishes while the agent is idle, CrustAgent **queues the completion notice for next-turn tail injection (`$0` token spend)** instead of waking the LLM autonomously—auto-waking **only** while an explicit `/goal` loop is active.

---

### D. Automations & Web Research (`3` tools)

| Tool | Modes | Purpose & Key Parameters | Gate Policy |
| :--- | :--- | :--- | :--- |
| **`schedule`** | `Normal` | `list`, `create`, `pause`, `resume`, or `delete` persistent recurring workspace automations (`hourly`, `daily`, `weekday`, `weekly`, `custom` 5-field cron). | Scoped to active workspace |
| **`web_fetch`** | `Normal`, `PlanLocked` | Fetch a public `https://` URL and extract clean Markdown/text (`max_chars` up to `24,000`; `2 MiB` download cap; DNS-pinned anti-SSRF; hop-by-hop redirect validation). | Allowed sites auto-run; Denied sites hard-deny; Unlisted sites prompt *(marks turn **web-tainted**)* |
| **`web_search`** | `Normal`, `PlanLocked` | Zero-key `https://` web search (DuckDuckGo HTML) returning titles, URLs, and snippets (`max_results` up to `15`). | Routed through URL Allow/Deny gate *(marks turn **web-tainted**)* |

---

### E. Artifacts & Interactive Human Flow (`5` tools)

| Tool | Modes | Purpose & Key Parameters |
| :--- | :--- | :--- |
| **`write_artifact`** | `Normal`, `PlanLocked` | Write/update `<filename>.md` + `.metadata.json` (`artifact_kind`: `general \| task_list \| walkthrough \| plan`, `push_to_user`, `request_feedback` with inline **Proceed** button). Auto-allowed in both Default and Turbo. |
| **`list_artifacts`** | All 3 Modes | List artifacts with summaries and UTC timestamps for `current_session` or across the `workspace`. |
| **`read_artifact`** | All 3 Modes | Read an artifact (with optional `start_line` / `end_line` slicing) from the active or prior same-workspace conversation. |
| **`ask_question`** | `Normal`, `PlanLocked` | Render `1–5` structured multiple-choice questions (`is_multi_select` + automatic free-text write-in) inline in chat and pause cleanly for your answer. |
| **`update_steps`** | `Normal`, `PlanLocked` | Render a live `1–12` step progress card (`pending`, `in_progress`, `done`, `skipped`, `failed`) inside the active turn. |

---

### F. Zero-Embedding Memory, Story & Cold-Boot Reconstruction (`14` tools)

| Tool | Modes | Purpose & Security Notes |
| :--- | :--- | :--- |
| **`memory_search`** | All 3 Modes | Hybrid SQLite FTS5 BM25 search across indexed long-term and episodic nodes (`Silent` nodes excluded). |
| **`memory_get`** | All 3 Modes | Fetch a full memory node by `node_id`, including provenance, mechanism, and Migration `009` transfer/contrast fields. |
| **`brain_core_file`** | All 3 Modes *(read-only when locked)* | `read` or `write` global `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` (`0600`, no symlinks, cap-enforced, **force-gated on web-tainted turns**). |
| **`brain_user_profile`** | All 3 Modes | `get` or `set` `user_name` and `preferred_address` in `user_profile.json`. |
| **`brain_read_history`** | All 3 Modes | Read `~/.crustagent/history.jsonl` reverse-chronologically (filterable by `workspace_only` and `user_name`). |
| **`brain_read_story`** | All 3 Modes | Read `conversations/<id>/story.md` verbatim from the active or a prior same-workspace session. |
| **`brain_read_transcript`** | All 3 Modes | Walk `transcript_compact.jsonl` or `transcript_full.jsonl` backwards (`tail` up to `50` steps or exact `step_index`). |
| **`read_skill`** | All 3 Modes | Load full `SKILL.md` instructions on demand into tool context. |
| **`brain_enter_reconstruction`** | `Normal` | Enter `ReconstructionLocked` (`/session-open`) mode when detecting a returning user greeting. |
| **`story_append`** | `Normal`, `PlanLocked` | Append a timestamped present-tense working trail beat (`open` or `verified`, optional `artifact_refs`) to `story.md` and `myStory.md`. |
| **`story_reflect`** | `Normal`, `PlanLocked` | Inspect and reconcile project story entries by `st_...` ID against verified workspace state. |
| **`story_update_sections`** | `Normal`, `PlanLocked` | Update structured `story.md` sections (`User`, `Goal`, `Trajectory` [append-only], `Open Threads`). |
| **`brain_promote`** | `Normal`, `PlanLocked` | Graduate or refine (`pr_...`) a verified cross-project habit in `global/promoted.md` (**force-gated on web-tainted turns**). |
| **`brain_forget`** | `Normal`, `PlanLocked` | Permanently hard-delete ephemeral noise or typos (`st_...` or `pr_...`) from Markdown and SQLite (`PRAGMA secure_delete = ON`). |
