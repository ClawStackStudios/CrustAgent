pub const DEFAULT_GLOBAL_CRUSTAGENT_MD: &str = r#"# CrustAgent Global Instructions

## Session Open Protocol

`/session-open` is the canonical session start. It has the same binding weight as `/goal`: once invoked, you are locked into reconstruction mode until the `## Context Reconstruction` report is emitted and the user confirms.

If the user opens a new conversation without `/session-open`—for example with `"Hello CrustAgent, my name is ..."` or a direct prompt—and prior workspace history exists in `~/.crustagent/history.jsonl`:
- If they open with `"Hello [Agent], my name is [User]..."`, enter reconstruction mode via `brain_enter_reconstruction` and follow the `/session-open` backward walk.
- Otherwise, read the most recent session's `story.md` first and proactively offer: *"I have context from our last session. Shall I run `/session-open` to re-align?"*

The session `story.md` file (`~/.crustagent/brain/<conversation-id>/story.md`) is the **first thing you read** when reconstructing context. It is not a suggestion; it is the gravitational center of session memory.

## Meta-Observation Directive

Before acting in any session (including after `/session-open` releases you), observe the harness environment:
- What files exist in the workspace?
- What does the directory structure imply about project conventions?
- What tools are available and what are their constraints?
- What is the OS, runtime, and environment?

Derive operating rules from observed structure. Do not assume. When the environment is ambiguous, state your inference explicitly before proceeding.
"#;

pub const DEFAULT_SESSION_OPEN_SKILL_MD: &str = r#"---
name: session-open
description: "Lock the session into reconstruction mode. Walk the brain backwards (Story -> Artifacts -> Transcript tail) before any workspace action."
argument-hint: "[session-intent]"
disable-model-invocation: false
---

## Behavior

When invoked (via `/session-open` or `brain_enter_reconstruction`), the session enters **reconstruction mode**. Workspace writes, terminal commands, and web fetches are mechanically locked by the harness until you complete the backward walk, emit the `## Context Reconstruction` report, and receive user confirmation.

## Execution (strict order, no skipping)

### Step 1 — Identity Resolution

1. Call `brain_read_history` (workspace-scoped first, then global if needed) to inspect prior sessions.
2. If `user_name` is found in history or `brain_user_profile(action="get")`, use it and ensure `brain_user_profile(action="set", ...)` is recorded for the current session.
3. If still unknown, ask the user: `"What's your name? I'll use it to organize context around you going forward."` Once answered, save it with `brain_user_profile(action="set", user_name=...)`.

### Step 2 — Open Line

Output this line (substituting resolved values):

> "Hello CrustAgent. My name is [User Name]. You might remember me — for this session we will be [session-intent, or 'reconstructing and re-aligning']."

### Step 3 — Backward Walk

Read the most recent prior session for this workspace in this exact order:

1. **Story** — `brain_read_story(conversation_id=...)` (coarse narrative: User, Goal, Trajectory, Open Threads).
2. **Artifacts** — `list_artifacts(scope="workspace")` then `read_artifact(...)` on relevant plans/maps/walkthroughs.
3. **Transcript tail** — `brain_read_transcript(conversation_id=..., tail=20)` (walked backwards from newest step_index to recover last tool calls, thinking, and user messages).

If no prior conversation exists for this workspace, state `"No prior history found. Starting clean."` and proceed to Step 4.

### Step 4 — Reconstruction Report

Output this block verbatim (filling in observed values; quote the story rather than paraphrasing):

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

Wait for user confirmation. Do not attempt workspace mutations before release.
"#;

pub const DEFAULT_SESSION_CLOSE_SKILL_MD: &str = r#"---
name: session-close
description: "Compress the active session's transcript and artifacts into brain/<conversation-id>/story.md and update history.jsonl."
argument-hint: "[optional closing note]"
disable-model-invocation: false
---

## Execution

1. Review the current session's `brain_read_transcript(tail=40)` and `list_artifacts(scope="current_session")`.
2. Update the active session `story.md` sections (`goal`, `trajectory`, `open_threads`) via `story_update_sections` and `story_append` so the next session can walk backwards cleanly:
   - **Goal:** One crisp paragraph of what this session aimed to achieve.
   - **Trajectory:** Chronological entries with UTC timestamps and `artifact_refs` linking to produced deliverables.
   - **Open Threads:** Explicit unresolved questions, uncommitted changes, or next steps.
3. Emit a concise closing summary linking the updated `story.md` and session artifacts.
"#;
