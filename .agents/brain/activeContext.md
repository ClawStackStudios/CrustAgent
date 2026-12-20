# Active Context

> Temporal working baseline updated by `/wake`. Last woven: 2026-12-20 (`Dream 1`).

## Active Branch & Baseline
- **Repo baseline:** `main` @ `92c8829` (merged `feat/tooling-alignment`: `TOOL-01`–`TOOL-08`, `TOOL-03b` PTY, `UI-01`–`UI-06`).
- **Active branch:** `chore/dream-consolidation`.
- **Open verification gap:** Live `tauri dev` UI checks remain unverified by the agent across `AskQuestionCard`, `TerminalView` + interactive PTY, `AutomationsView`, and `UI-01`–`UI-06`.

## Active Invariants (Pointers to Ratified LTM)
- **Read the live body before cutting or claiming** → `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming` (weight `5`).
- **Reuse existing seams before new schema or signatures** → `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn` (weight `6`).
- **Trust boundaries separate human authority from agent execution** → `long-term/constraints.md § Trust Boundary Separates Human Authority From Agent Autonomy` (weight `4`).
- **Static green gates never prove runtime UI/OS behavior:** Separate build/test-verified claims from live-observed `tauri dev` truth.
- **Prune by correspondence, not coherence:** Trim active ephemeral noise; keep conditional negative lessons and git-anchored silent seeds.

## Operational Seeds
- **`mechanical-receipts-over-prose`:** Prefer deterministic checks (`code_metrics.py`, `tool_runs`, `evidence.py`) over prose claims of completion.
- **`online-promotion-offline-dream`:** Keep online task-grounded promotion with the waking agent and offline cross-corpus synthesis with isolated `dreamer`.
- **`exact-source-anchoring`:** Anchor claims and rebuttals to exact file bytes/quotes—including auditing my own prior phrasing first.
- **`standalone-frame-batching`:** Buffer arbitrary binary streams (e.g., PTY output) into standalone valid frames (~20ms base64) inside the producer thread.
- **`module-level-empty-constants`:** Always hoist `EMPTY_*` constants to module scope in Zustand v5 selectors (`?? []` loops at runtime despite green `tsc`).

## Watchpoints
- **Bracketed `DRAFT` headings:** Standardize future `myStory.md` drafts as `## [YYYY-MM-DD] — DRAFT` so automated cold-boot counters never undercount unbracketed headings (Dream 1 caught `8` actual vs. `6` reported).
- **Accumulating patterns (2/3):** `module-level-empty-constants` and code-only `<300` LOC / `<=3` nesting modularity each need 1 more formal `decisionsMade.md` validation before promotion.

## Prospective Priming
- **Salience shift:** Catch unverified API/store identifiers (`setMode` vs. `setActiveTab`, crate deps in `src-tauri`, `BrainDb` method names) and unverified live UI surfaces *before* building or declaring completion.
- **Primed frame:** Treat existing owners (`GateCoordinator`, `ActiveTerminalRegistry`, `tool_runs`, `PlanMode`) as the default host for new capabilities before proposing new migrations or widened signatures.
- **Habit shift:** Reinforce live-body reading and human/agent boundary separation; downscale reflexive guessing under momentum and self-blame framing.
