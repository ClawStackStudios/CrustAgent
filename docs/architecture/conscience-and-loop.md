# Agent Loop, Slash Modes & Gephyros Conscience

CrustAgent runs a deterministic, single-flight **ReAct agent loop** (`loop_engine/mod.rs`) with explicit mode locks, verification gates, and an optional two-lane background conscience that catches loops before they waste minutes and tokens.

---

## 1. The Turn Lifecycle

```mermaid
flowchart LR
  U["User Message"] --> Route["4-Tier Slash Router<br/>Built-in &gt; Workflow &gt; Skill &gt; Plain"]
  Route --> Ctx["Assemble Context<br/>Frozen Prefix + Delta Tail"]
  Ctx --> LLM["Stream OpenRouter SSE<br/>(Text + Thinking + Tool Calls)"]
  LLM -->|"Tool Calls"| Batch["Sequential Tool Batch<br/>1:1 tool_call_id closure"]
  Batch -->|"More Steps (&lt;=25)"| Ctx
  LLM -->|"Final Reply"| Stop["Stop Hooks &amp; Evidence Gate<br/>(Plan / Reconstruction / Goal)"]
  Stop -->|"Pass"| Done["Persist + Emit Usage"]
  Stop -->|"Missing Evidence"| Ctx
```

- **Strict 1:1 `tool_call_id` closure:** If you cancel a turn or deny a tool mid-batch, every remaining tool call in that turn receives a synthetic `skipped` / `cancelled` tool message so provider message history never desyncs.
- **Graceful cancellation:** Clicking **Stop** cancels the active SSE stream and terminates any running child process group cleanly.

---

## 2. Built-In Operational Slash Modes

| Command | Mode / Lock | What It Does |
| :--- | :--- | :--- |
| **`/interview`** | Skill (`Normal`) | Optional natural 1–2 question/turn introduction drafting global `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` with preview-before-write. |
| **`/session-open [intent]`** | `ReconstructionLocked` | Blocks workspace mutations while the agent walks backwards (`Story → Artifacts → Transcript tail`) and outputs `## Context Reconstruction`. |
| **`/plan [objective]`** | `PlanMode::Locked → AwaitingProceed` | Read-only exploration until `PLAN.md` is written, surfacing an inline **Proceed** button before any file edits can run. |
| **`/distill [skill\|plugin] [session\|corpus]`** | `PlanMode::Locked → AwaitingProceed` | Reverse-engineers a session or corpus into a blueprint (`DISTILL_PLAN.md`) and writes the skill/plugin only after you click **Proceed**. |
| **`/goal <objective>`** | `GoalStatus::Active` | Autonomous multi-turn loop with a **25-continuation ceiling**, 3-strike identical-error pause, **SQLite `tool_runs` evidence verification** (`task_evidence.rs`) before allowing "Done", and `$0` cold-boot pause on restart. |
| **`/cancel-goal`** | `GoalStatus::Cancelled` | Stops an active `/goal` run immediately. |
| **`/compact [focus]`** | Compaction | Runs Pre-Compaction Story Flush and checkpoints older messages into a clean new KV-cache epoch. |
| **`/dream`** | Background Dreamer | Runs cross-conversation consolidation (`brain/dreamer.rs`) surfacing durable habits and cleanup proposals in the **REM · Dream** view. |
| **`/story`** | Skill (`Normal`) | Drafts a causal, first-person autobiographical narrative and decision record (`myStory.md` / `decisionsMade.md`) gated by your approval. |

---

## 3. Periodic Nudges (Built-In & Custom)

Instead of bloating `messages[0]` with nagging reminders, CrustAgent injects lightweight, tail-only `<crustagent_nudge>` prompts only when due:
- **Built-in cadences:** Periodic Story Trail updates, Reflection checks (`prune by correspondence, not coherence`), Promotion candidates, and Task Progress alignment.
- **Custom Nudges (`Settings → Custom Nudges`):** Define your own prompt + cadence (every `N` turns or every `N` tool calls), scoped globally or per workspace.

---

## 4. Gephyros Two-Lane Conscience (Optional Sidecar)

When enabled in **Settings → OpenRouter & Models / Background Agent**, CrustAgent pairs its deterministic loop monitor (`gephyros_loop.rs`) with an optional **Decisions model** (via OpenRouter `/api/v1/decisions`) and background classifier:

```mermaid
flowchart LR
  Turn["Active Turn"] --> Fast["Lane 1: Core Instincts<br/>6 deterministic grounding checks"]
  Turn --> Monitor["Deterministic Loop / Drift Monitor<br/>(Productive = $0 extra spend)"]
  Monitor -->|"StuckLoop or Drift"| Slow["Lane 2: Slow-Lane Conscience<br/>Classifier + Pinned Indexed Memory Map"]
  Slow -->|"Tailored Socratic Question"| Dec["Decisions Model"]
  Dec -->|"Calm 'Internal Insight' Nudge"| Main["Main Model Tail"]
```

- **Healthy turns cost `$0` extra:** While `LoopDriftState::Productive` holds, the slow-lane classifier never fires.
- **Scar-grounded Socratic questions:** When a loop or drift is detected, `build_conscience_prompt_with_memory()` passes the compact labels-only `## Indexed Memory` map so the Socratic question can ground its insight in real past scars from your project.
- **Strict blind isolation:** Internal model names never leak into the main prompt (`CORE_SYSTEM_PROMPT` and conscience sanitization filter them out).
