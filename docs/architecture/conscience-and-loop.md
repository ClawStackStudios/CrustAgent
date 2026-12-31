# Agent Loop, Slash Modes & Compass / Gephyros Conscience

CrustAgent runs a deterministic, single-flight **ReAct agent loop** (`crates/crustagent-core/src/loop_engine/mod.rs`) with explicit mode locks, SQLite-backed completion verification, and an optional pre-stroke **Compass** sidecar powered by OpenRouter's `/api/v1/decisions` endpoint and Gephyros signal evaluation.

---

## 1. The Turn Lifecycle

```mermaid
flowchart LR
  U["User Message"] --> Route["4-Tier Slash Router<br/>Built-in &gt; Workflow &gt; Skill &gt; Plain"]
  Route --> Ctx["Assemble Context<br/>Frozen Prefix + Delta Tail"]
  Ctx --> LLM["Stream OpenRouter SSE<br/>(Text + Thinking + Tool Calls)"]
  LLM -->|"Tool Calls"| Batch["Sequential Tool Batch<br/>Compass + 5-Stage Gate + 1:1 ID Closure"]
  Batch -->|"More Steps (&lt;=25)"| Ctx
  LLM -->|"Final Reply"| Stop["Stop Hooks &amp; Evidence Gate<br/>(Plan / Reconstruction / Goal)"]
  Stop -->|"Pass"| Done["Persist + Emit Usage"]
  Stop -->|"Missing Evidence"| Ctx
```

- **Strict 1:1 `tool_call_id` closure (`tool_batch.rs`):** If you click **Stop** (`Ctrl+.` / `Cmd+.`) or deny a gated tool mid-batch, every remaining unexecuted `tool_call` in that assistant message receives a synthetic `cancelled` / `skipped` tool response so provider conversation history never corrupts.
- **Process-group cancellation:** Cancelling a turn aborts the SSE HTTP stream, resolves pending gate channels, and reaps active child command process groups cleanly.
- **25-step per-turn safety bound:** Prevents runaway single-turn tool loops while preserving partial progress.

---

## 2. Operational Slash Commands & State Locks

| Command | Engine State / Tier | Exact Runtime Behavior |
| :--- | :--- | :--- |
| **`/interview`** | Tier 3 Skill (`Normal`) | Optional natural 1–2 question/turn introduction drafting global `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` with hard preview-before-write. |
| **`/session-open [intent]`** | Tier 1 (`ReconstructionLocked`) | **Locks out all file writes, `run_command`, `write_artifact`, and story mutations** (`14` read-only tools exposed) until the agent walks backwards (`Story → Artifacts → Transcript tail`) and outputs a `## Context Reconstruction` report. *(Also triggerable by the model on returning greetings via `brain_enter_reconstruction`.)* |
| **`/plan [objective]`** | Tier 1 (`PlanMode::Locked → AwaitingProceed`) | **Locks out workspace mutations and `run_command`** (`24` read/web/artifact/story tools exposed) while exploring the repo. Writing a `plan` artifact (`PLAN.md`) transitions to `AwaitingProceed` and surfaces an inline **Proceed** card (or auto-proceeds if **Settings → General → Plan Review Policy** is set to `Auto-Proceed`). |
| **`/distill [skill\|plugin] [session\|corpus]`** | Tier 1 (`PlanMode::Locked → AwaitingProceed`) | Audits deterministic session/corpus receipts (`tool_runs`, `agent_edits.json`, `story.md`), drafts `DISTILL_PLAN.md` behind the same `PlanMode` gate, and writes the skill or plugin only after you click **Proceed**. |
| **`/goal <objective>`** | Tier 1 (`GoalStatus::Active`) | Autonomous multi-turn continuation loop capped at **25 continuations**, with a **3-strike identical-error pause**, **SQLite `tool_runs` verification receipts** (`task_evidence.rs` blocks premature completion claims when tasks lack real test/build evidence), and **`$0` cold-boot safety** (restarting the app pauses active goals rather than spending tokens silently). |
| **`/cancel-goal`** | Tier 1 (`GoalStatus::Cancelled`) | Terminates an active `/goal` loop immediately. |
| **`/compact [focus]`** | Tier 1 (Compaction) | Runs a **Pre-Compaction Story Flush**, summarizes older turns into a `CompactionCheckpointRecord` (preserving your optional `[focus]` directive), and rolls a fresh frozen-prefix KV-cache epoch. |
| **`/dream`** | Tier 1 (Background Dreamer) | Runs read-only cross-conversation synthesis (`brain/dreamer.rs`) and surfaces proposals in **Right Panel → Brain → REM · Dream**. |
| **`/story`** · **`/session-close`** | Tier 3 Seeded Skills (`Normal`) | Structured session trail update and clean end-of-session handoff summary. |

*(For the exact per-tool availability table across `Normal`, `PlanLocked`, and `ReconstructionLocked`, see [Built-In 32-Tool Reference & Mode Locks](/architecture/tools-and-modes).)*

---

## 3. Periodic Ephemeral Nudges (Built-In & Custom)

Instead of cluttering `messages[0]` with permanent nagging prose, `loop_engine/nudges.rs` injects ephemeral `<crustagent_nudge>` reminders into the outbound turn tail **only when their turn or tool-call cadence comes due** (never persisted as fake user bubbles):

- **Built-in cadences:** Story trail updates (`story_append`), reflection against live files (`story_reflect` — *"prune by correspondence, not coherence"*), promotion/cleanup reminders (`brain_promote` / `brain_forget`), and active task checklist alignment.
- **Custom Nudges (`Settings → Custom Nudges`):** Create your own reminders fired every `N` turns or every `N` tool calls, scoped globally or to a specific workspace.

---

## 4. Pre-Stroke `Compass` & Gephyros Conscience Architecture

CrustAgent pairs **Layer 1 prompt/nudge grounding** with an optional **Layer 2 Decisions Sidecar** (`loop_engine/compass_hook.rs` + `gate/gephyros*.rs`) so the primary chat model never knows a sidecar is watching until a concrete conflict is surfaced.

### What Runs Live Today: Pre-Stroke `Compass → CallosalSignal`
When you enable **Decision Model** in **Settings → OpenRouter & Models → Decision Model** (and verify connectivity with its **Test** button):

```mermaid
flowchart LR
  Stroke["Mutating Tool Call<br/>(write / replace / multi_replace / run_command)"] --> Req["Compass Request<br/>Session Intent + User Spec<br/>+ Active Phase + Recent Tool Digest"]
  Req --> OR["OpenRouter /api/v1/decisions"]
  OR --> Sig["Gephyros CallosalSignal<br/>evaluate_signal() + NaN / Causal Guards"]
  Sig -->|"NoSignal / Hypothesis"| Go["Proceed ($0 friction)"]
  Sig -->|"SoftDelta (or Turbo file edit)"| Soft["Ephemeral Soft-Nudge in Turn Tail"]
  Sig -->|"HardConflict / Dilemma / HardVeto (Default mode, or Turbo run_command)"| Gate["Inline Human Compass Gate"]
```

1. **Zero overhead on reads & artifacts:** `check_compass_before_tool()` fires *only* when `decision_model_enabled` is on and the tool is a mutating stroke (`write_to_file`, `replace_file_content`, `multi_replace_file_content`, `run_command`—`write_artifact` is explicitly exempt).
2. **Deterministic Gephyros signal hygiene (`gate/gephyros.rs`):** Converts raw decision scores (`f64::NAN`-guarded, separating `Refusal`/`Unknown` from `Aligned`) into a `CallosalSignal`. Vague flags without a causal context snapshot downgrade automatically instead of spamming false alarms.
3. **Mode-aware delivery (`Default` vs. `Turbo`):**
   - In **Default** mode, `HardConflict`, `Dilemma`, and `HardVeto` pause at an inline human Compass gate (`Allow`, `Deny`, or steer with guidance), while `SoftDelta` injects a quiet tail nudge.
   - In **Turbo** mode, file edits downgrade Compass escalations to **advisory tail soft-nudges** so code edits stay fluid, while **`run_command` still escalates hard conflicts to the human gate**.

### Engine Primitives Staged for Full Multi-Turn Wiring (`gate/gephyros_*.rs`)
Alongside live pre-stroke `Compass`, `crustagent-core::gate` ships unit-tested multi-turn Gephyros primitives ready for the next `LoopEngine` integration seam:
- **6 Core Instinct checks & `gephyros_loop.rs`:** Deterministic turn-health drift monitor (`Productive` = `$0` extra spend vs. `StuckLoop` / `Drift`).
- **Persistent cross-turn `ConflictTracker` & `ConscienceQueue` (`gephyros_conscience.rs`):** Slow-lane Socratic probe builder (`build_conscience_prompt_with_memory()`) that pairs the shared `≤1,500`-char labels-only `## Indexed Memory` map with `DecisionQuestion::Score` to deliver scar-grounded internal-insight nudges while stripping internal model identifiers.
