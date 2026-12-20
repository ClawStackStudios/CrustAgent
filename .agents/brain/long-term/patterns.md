# Long-Term Patterns

> Ratified architectural and workflow patterns (weight >= 3). Append-only history; `pinned: true` entries are immune to decay.

## Reuse Existing Seams Over New Schema or Signature Churn
**weight**: 6 | **last validated**: 2026-12-20 | **first observed**: 2026-12-16 | **pinned**: false

Host new transient or stateful capabilities inside existing owners (`GateCoordinator`, `ActiveTerminalRegistry`, `PlanMode::Locked -> AwaitingProceed`, `tool_runs`, `agent_edits.json`, `tools/mod.rs`) before introducing new SQLite migrations, crate dependencies, or widened public signatures.

**History:**
- 2026-12-16: Stored latest-only agent diffs in per-conversation `agent_edits.json` instead of Migration 006.
- 2026-12-16: Derived `TaskEvidenceSnapshot` from persisted `tool_runs` rows instead of a new table.
- 2026-12-19: Resolved `Turbo` escalations at `tools/mod.rs` seam instead of threading `PermissionMode` through 15+ test call sites.
- 2026-12-19: Reused `PlanMode::Locked -> AwaitingProceed` for `/distill` blueprint gate.
- 2026-12-19: Hosted `QuestionCoordinator`, `TaskRegistry`, `PersistentShellRegistry`, and `PtyRegistry` inside existing coordinators for automatic `graceful_shutdown()`.
- 2026-12-20: Moved `list_due_automations_now()` into `crustagent-core` instead of adding `chrono` to `src-tauri/Cargo.toml`.

**Shaped perspective:** This holds because existing owners already carry lifecycle, shutdown, persistence, and test-harness wiring, so reusing them minimizes blast radius and signature churn. It would break if a new concern required independent cross-session SQL queries, incompatible security isolation, or pushed the host file past the 300–500 LOC ceiling. What it costs to maintain is discipline to inspect existing owners thoroughly before designing and to extract cohesive submodules once an owner approaches crowding.
