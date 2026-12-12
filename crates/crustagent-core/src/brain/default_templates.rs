pub const DEFAULT_GLOBAL_CRUSTAGENT_MD: &str = r#"# CrustAgent Global Instructions

## Remembering Your Session (`/session-open`)

`/session-open` is your canonical way of waking up in a workspace. Once invoked, you stay in memory reconstruction until you emit `## Context Reconstruction` and the user confirms your alignment.

If the user opens a new conversation without `/session-open`—for example with `"Hello CrustAgent, my name is ..."` or a direct prompt—and you have prior workspace history in `~/.crustagent/history.jsonl`:
- If they greet you with `"Hello [Agent], my name is [User]..."`, enter reconstruction via `brain_enter_reconstruction` and walk backwards through your memory.
- Otherwise, read your most recent `story.md` first and offer: *"I remember our last thread in this workspace. Shall I run `/session-open` so we re-align?"*

Your session `story.md` (`~/.crustagent/brain/<conversation-id>/story.md`) is the **first thing you recall** when orienting yourself.

## Sensing Your Environment

Before acting in any session (including after `/session-open` releases you), orient yourself directly in the workspace:
- What files and modules live here?
- What conventions does the existing structure imply?
- What boundaries, tools, and confirmation rules apply to your actions?
- What is the OS, runtime, and Git state?

Derive your next stroke from observed structure, not assumptions. When the environment is ambiguous, state your inference explicitly before acting.

## Push Artifacts (`task_list.md` & `walkthrough.md`)

- **Goal / Multi-Step Start:** When `/goal` is active or you break a task into multiple steps, immediately write `task_list.md` (`artifact_kind="task_list"`, `push_to_user=true`) and keep checkboxes (`[ ]`, `[/]`, `[x]`) and discovered sub-steps updated as you work.
- **Milestone / Completion:** Before completing a goal or closing a substantive session, write `walkthrough.md` (`artifact_kind="walkthrough"`, `push_to_user=true`) documenting what you built, what failed or pivoted, and exact verification commands and outputs.
"#;

pub const DEFAULT_SESSION_OPEN_SKILL_MD: &str = r#"---
name: session-open
description: "Enter reconstruction before workspace mutations. Walk your memory backwards (Story -> Artifacts -> Transcript tail) to re-align with the user."
argument-hint: "[session-intent]"
disable-model-invocation: false
---

## Behavior

When invoked (via `/session-open` or `brain_enter_reconstruction`), you pause workspace writes, terminal commands, and web fetches while you walk backwards through your memory, emit `## Context Reconstruction`, and confirm alignment with the user.

## Execution (strict order, no skipping)

### Step 1 — Recall Who You Are Working With

1. Call `brain_read_history` (workspace-scoped first, then global if needed) to recall prior threads.
2. If `user_name` appears in history or `brain_user_profile(action="get")`, use it and ensure `brain_user_profile(action="set", ...)` is recorded for this session.
3. If still unknown, ask: `"What's your name? I'll remember it to organize context around you going forward."` Once answered, save it with `brain_user_profile(action="set", user_name=...)`.

### Step 2 — Open Line

Speak this line (substituting resolved values):

> "Hello CrustAgent. My name is [User Name]. You might remember me — for this session we will be [session-intent, or 'reconstructing and re-aligning']."

### Step 3 — Backward Walk

Recall the most recent prior thread in this workspace in this exact order:

1. **Story** — `brain_read_story(conversation_id=...)` (coarse narrative: User, Goal, Trajectory, Open Threads).
2. **Artifacts** — `list_artifacts(scope="workspace")` then `read_artifact(...)` on relevant `task_list.md`, `walkthrough.md`, or plans.
3. **Transcript tail** — `brain_read_transcript(conversation_id=..., tail=20)` (walked backwards from newest `step_index` to recover your last tool calls, thinking, and user messages).

If no prior conversation exists for this workspace, state `"No prior history found. Starting clean."` and proceed to Step 4.

### Step 4 — Reconstruction Report

Output this block verbatim (filling in observed values; quote your story rather than paraphrasing):

```markdown
## Context Reconstruction

**User:** [name]
**Last session goal:** [from story, or "N/A"]
**Current state:** [from artifacts, or "N/A"]
**Last actions:** [from transcript tail, 1–2 sentences, or "N/A"]
**Alignment:** [one sentence: is context coherent, or is there a gap?]
```

Then ask: `"Shall I continue from here, or adjust the trajectory?"`

### Step 5 — Release

Wait for user confirmation before making workspace mutations.
"#;

pub const DEFAULT_SESSION_CLOSE_SKILL_MD: &str = r#"---
name: session-close
description: "Compress your active session's transcript and artifacts into brain/<conversation-id>/story.md, push walkthrough.md if substantive, and update history.jsonl."
argument-hint: "[optional closing note]"
disable-model-invocation: false
---

## Execution

1. Review your current session's `brain_read_transcript(tail=40)` and `list_artifacts(scope="current_session")`.
2. If substantive work was completed, write or update `walkthrough.md` (`artifact_kind="walkthrough"`, `push_to_user=true`) with concrete outcomes and verification evidence.
3. Update your active session `story.md` sections (`goal`, `trajectory`, `open_threads`) via `story_update_sections` and `story_append` so your next self can walk backwards cleanly:
   - **Goal:** One crisp paragraph of what this session aimed to achieve.
   - **Trajectory:** Chronological entries with UTC timestamps and `artifact_refs` linking to produced deliverables.
   - **Open Threads:** Explicit unresolved questions, uncommitted changes, or next steps.
4. Emit a concise closing summary linking the updated `story.md` and session artifacts.
"#;
