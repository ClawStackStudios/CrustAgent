# Long-Term Patterns

> Ratified architectural and workflow patterns (weight >= 3). Append-only history; `pinned: true` entries are immune to decay.

## Reuse Existing Seams Over New Schema or Signature Churn
**weight**: 29 | **last validated**: 2026-12-31 | **first observed**: 2026-12-16 | **pinned**: false

Host new transient or stateful capabilities inside existing owners (`GateCoordinator`, `ActiveTerminalRegistry`, `PlanMode::Locked -> AwaitingProceed`, `tool_runs`, `agent_edits.json`, `tools/mod.rs`) before introducing new SQLite migrations, crate dependencies, or widened public signatures.

**History:**
- 2026-12-16: Stored latest-only agent diffs in per-conversation `agent_edits.json` instead of Migration 006.
- 2026-12-16: Derived `TaskEvidenceSnapshot` from persisted `tool_runs` rows instead of a new table.
- 2026-12-19: Resolved `Turbo` escalations at `tools/mod.rs` seam instead of threading `PermissionMode` through 15+ test call sites.
- 2026-12-19: Reused `PlanMode::Locked -> AwaitingProceed` for `/distill` blueprint gate.
- 2026-12-19: Hosted `QuestionCoordinator`, `TaskRegistry`, `PersistentShellRegistry`, and `PtyRegistry` inside existing coordinators for automatic `graceful_shutdown()`.
- 2026-12-20: Moved `list_due_automations_now()` into `crustagent-core` instead of adding `chrono` to `src-tauri/Cargo.toml`.
- 2026-12-20: Fixed `/dream` seam repair by wiring existing `myStory.md` registers instead of adding new files.
- 2026-12-21: Wired optional Layer 2 `Compass` sidecar into existing tail-only `EphemeralNudge` and `GateVerdict::Prompt` pipes.
- 2026-12-21: Reused `StepChecklistCard` for both `DreamProgress` and per-turn `update_steps` inside `MessageTurn.tsx`.
- 2026-12-21: Tested documented cross-session SQL breaking condition cleanly for `crustagent-memory` (SQLite graph/FTS5 in `crustagent.db`, Migration `008`, Markdown source of truth).
- 2026-12-21: Chose one shared Rust engine (`crustagent-core::memory`) with two thin shells over duplicating cognitive rules.
- 2026-12-21: Moved hybrid FTS5 `ln_1p` scoring from SQLite SQL into Rust (`store.rs`) to avoid SQLite math extensions.
- 2026-12-22: Kept `.agents/brain/` flat and upgraded `memory/SKILL.md` in place instead of adding a `short-term/` folder or 7th skill.
- 2026-12-22: Used scoped `GIT_CONFIG_*` hooks + `User-Intention:` trailer from `conv_now.session_intent` with `export`/`unset` in `persistent_shell.rs`.
- 2026-12-23: Locked the 12-file Core Brain Contract, extended `hook_common.py` LTM overwrite guard, fixed `pty_spawn` with 1-line `async`, and added Trigger E to `forgetter`.
- 2026-12-25: Landed `362ed508`'s five-column transfer/contrast delta as forward-only Migration `009` without breaking live `008_memory_graph` DBs (`48d4b93`).
- 2026-12-26: Reused existing `archived_at` column for the in-sidebar Active/Archived filter instead of adding a separate archive table (`2379b68`, `fa7d9a2`).
- 2026-12-28: Snapped optional `/interview` hydration onto existing `loop_engine/mod.rs` and `user_profile.json` seams with zero SQLite migrations (`40f7cb8`, `2735694`).
- 2026-12-30: Retired `Request Review` via a zero-migration `"request_review"` serde/parse alias onto `Secure`, and hosted `prefix_cache.rs` inside `LoopEngine` with zero signature churn (`8606f26`).

**Shaped perspective:** This holds because existing owners already carry lifecycle, shutdown, persistence, and test-harness wiring, so reusing them minimizes blast radius and signature churn. It would break if a new concern required independent cross-session SQL queries, incompatible security isolation, or pushed the host file past the 300–500 LOC ceiling. What it costs to maintain is discipline to inspect existing owners thoroughly before designing and to extract cohesive submodules once an owner approaches crowding.

## Keep Code Files Under 300 LOC and Nesting at 3 or Less
**weight**: 11 | **last validated**: 2026-12-31 | **first observed**: 2026-12-16 | **pinned**: false

Enforce `<300` LOC and `<=3` nesting depth strictly on code files (excluding Markdown/docs) by extracting focused single-responsibility modules and flattening control flow with early returns.

**History:**
- 2026-12-16: Extracted `code_metrics.py`, flattened `hook_common.py:223`, and split test suites (`13/13` passing, strict audit Exit 0).
- 2026-12-17: Separated `evidence.py` (`<120` LOC) instead of crowding `ksd_audit.py` toward the 300-LOC ceiling (`14/14` plugin tests passing).
- 2026-12-19: Extracted dedicated `useArtifactCommentsStore.ts` (65 LOC) instead of pushing `useBrainPanelStore.ts` (294 LOC) over 300 lines.
- 2026-12-23: Split `store_row.rs`, `lifecycle_types.rs`, and `test_brain_contract.py` to keep code files under 300 LOC (`hook_common.py` flagged at `293/300`).
- 2026-12-25: Split `gephyros_types.rs` (`147` LOC) when `gephyros.rs` reached `358` LOC (`595a26b`).
- 2026-12-26: Extracted `useFilePreviewStore.ts`, `ProjectTreeChatRow.tsx`, `useArchiveStore.ts`, and `brainVibes.ts` to keep stores and components under 300 LOC (`60ab5ef`).
- 2026-12-28: Built `MemoryRiver.tsx` (`255` LOC), extracted `CoreBudgetPill.tsx` (`91` LOC) keeping `ComposerDock.tsx` at `288` LOC, and tightened `session_story.rs` from `303` to `285` LOC (`40f7cb8`, `0a03e20`).
- 2026-12-30: Split `policy_tests.rs` (keeping `policy.rs` at `238` LOC) and built 66-LOC `MermaidBlock.vue` (`c0eeeed`).

**Shaped perspective:** This holds because small, flat modules keep control flow readable inside one view and isolate blast radius during edits and audits. It would break if artificial splitting fragmented tightly coupled state machines across files that only make sense read together, or if Markdown specs were wrongly flagged. What it costs to maintain is an earlier extraction step when an owner approaches ~280 lines and mechanical guardrails (`code_metrics.py`) to catch drift.
