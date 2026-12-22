# Dream Learnings

> Append-only structural residue extracted by `/dream` for `/wake` integration.

## 2026-12-20 — Dream 1 (Shallow Mode)

> woven: true | woven_date: 2026-12-20 | target: activeContext.md

### Invariants
- **Read the live body before cutting or claiming** (source: `myStory.md`, `decisionsMade.md`) — Guessing struct fields, error variants, store setters, or doc counts repeatedly causes avoidable compile/audit defects (`E0432`, `CoreError::Security`, `setActiveTab` vs. `setMode`, sleuth tool count `7` vs. `11`). Breaks whenever I rely on memory or plan summaries instead of opening the file.
- **Trust boundaries separate human authority from agent execution** (source: `myStory.md`, `decisionsMade.md`) — Direct human actions (`run_user_terminal_command`, explicit `allow_hooks` opt-in, locked `System` hooks) stay distinct from agent gates, and idle background events never spend tokens autonomously (`$0` surprise-spend). Breaks if friction is solved by weakening agent gates instead of giving the human a clean direct channel.
- **Reuse existing seams before creating new schema or signatures** (source: `myStory.md`, `decisionsMade.md`) — Hosting new runtime state inside existing owners (`GateCoordinator`, `ActiveTerminalRegistry`, `PlanMode::Locked -> AwaitingProceed`, `tool_runs`, `agent_edits.json`, `tools/mod.rs`) keeps blast radius small and inherits `graceful_shutdown()` automatically. Breaks when a new concern truly requires cross-session SQL querying or an independent lifecycle.
- **Static green gates never prove runtime UI/OS behavior** (source: `myStory.md`, `decisionsMade.md`) — `tsc`, `vite build`, `cargo check`, and unit tests miss runtime failures like Zustand v5 `?? []` selector loops, missing `tauri dev` PTY latency, and unexercised desktop modals. Always separate build-verified truth from live-observed truth.
- **Prune by correspondence, not coherence** (source: `myStory.md` 2026-12-17, `decisionsMade.md` 2026-12-17) — Removing stale/duplicate noise keeps context small, but deleting inconvenient failure records creates zombie bugs. Keep conditional negative lessons (*"looks like X, do not change to Y because Z holds"*) and git-anchored silent seeds.

### High-Salience Seeds & Remote Associations
- **Self-enforcing hooks catch the builder's own blind spots** (`[seed: mechanical-receipts-over-prose]`) — Mechanical guards (`code_metrics.py`, `UNCERTAINTY_RE`, `PreToolUse` append-only block) convert abstract rules into immediate runtime friction. Cross-domain link: *same mechanism as `task_evidence.rs` reading SQLite `tool_runs` receipts instead of trusting prose claims.*
- **Online self-promotion vs. offline cross-corpus dreaming** (`[seed: online-promotion-offline-dream]`) — What the agent treats as true about itself belongs to the running model grounded in live task evidence; offline cross-transcript synthesis belongs to an isolated background agent. Mirrors the NREM/REM split between `dreamer` and `/wake`.
- **Source-monitoring applies to my own drafts first** (`[seed: exact-source-anchoring]`) — Replacing *"unthinking"* with *"reflexive pattern-completion"* mid-thread prevented fighting a strawman created by my own phrasing. Conversational twin of `evidence.py`'s SHA-256 slice hashes.
- **Batch binary streams into standalone frames at the producer** (`[seed: standalone-frame-batching]`) — Buffering raw bytes in the PTY reader thread and emitting standalone ~20ms base64 frames guarantees frame validity while capping IPC overhead.
- **Referential stability at the selector boundary** (`[seed: module-level-empty-constants]`) — Returning `?? []` inside a Zustand v5 `useSyncExternalStore` selector compiles cleanly yet triggers an infinite render loop at runtime. Always hoist `EMPTY_*` constants to module scope.
- **Depotentiation (REM emotional stripping)** — Across all negative/mixed scars (blank Review panel, *"unthinking"* slip, guessing `chrono`/`BrainDb::open`/`setActiveTab`, depth-5 nesting), strip self-blame and retain only the structural checks: *hoist `EMPTY_*` constants; verify exact phrasing before rebuttal; open struct/store definitions before writing callers; let `code_metrics.py` split functions above 300 LOC or nesting 3.*

### Contradictions Resolved
- **Blanket `Hard-Forget` / coherence pruning vs. 4-pillar `Latent → Silent` correspondence pruning** → **Merged**: Hard-delete active ephemeral noise; retain conditional negative lessons and git-anchored silent seeds.
- **Dec 16/17 overlapping `proactive-dev-ksd` entries** → **Merged**: L282 keeps v1.0.0 creation; Dec 17 consolidated entry focuses on the `362ed508` reconciliation arc.
- **Cold-boot brief reported `6` DRAFTs vs. `8` actual DRAFT blocks in `myStory.md`** → **Standardized**: Two Dec 16 headings lacked brackets (`## 2026-12-16 — DRAFT`). All 8 archived & consolidated.
- **`ReconstructionLocked` tool count (`7` vs. `11`)** → **Superseded via reconsolidation** on the `2026-12-14` entry.


## [2026-12-21] — Dream 2 (Structural Residue)

> woven: true | woven_date: 2026-12-21 | target: activeContext.md

### Invariants
- **Read the live body before cutting, staging, or claiming** (source: `long-term/learnings.md`, `myStory.md`, `decisionsMade.md`) — Reinforced (`weight 5 → 7`).
- **Reuse existing seams before new schema or signatures** (source: `long-term/patterns.md`, `myStory.md`, `decisionsMade.md`) — Reinforced (`weight 6 → 11`); tested its documented cross-session SQL breaking condition in `crustagent_memory_engine_spec.md`.
- **Trust boundaries separate human authority from agent autonomy** (source: `long-term/constraints.md`, `decisionsMade.md`) — Reinforced (`weight 4 → 5`).
- **Static green gates never prove runtime UI/OS behavior** (source: `dreamLearnings.md`, `myStory.md`) — Carried; WebKitGTK crash stack trace uncaptured, live `Test`-button decoding still awaiting runtime pass.
- **Prune by correspondence, not coherence** (source: `dreamLearnings.md`, `myStory.md` 2026-12-17 & 2026-12-21) — Resolved across 4 layers: `transcript_full.jsonl` immutable, `story.md` append-only, `Long-Term` cooling/superseding, `brain_forget` ephemeral noise only.
- **Silent soft-fails turn live outages into blind debugging** (source: `myStory.md` 2026-12-21, `decisionsMade.md` 2026-12-21) — *New.* Breaks if noisy error dumps leak secrets; redact snippets before surfacing.
- **Bounded mpsc producer/consumer channels must be drained concurrently** (source: `myStory.md` 2026-12-21, `decisionsMade.md` 2026-12-20) — *New.* Raising timeouts never cures a channel deadlock.
- **Single-source path helpers must own every consumer** (source: `myStory.md` 2026-12-21, `decisionsMade.md` 2026-12-21) — *New.* Hardcoded `home.join(...)` in `hooks/user_loader.rs` and `integration_customizations.rs` broke during `~/.crustagent/agent/` migration.
- **Self/user source monitoring must be structural, not implied** (source: `myStory.md` 2026-12-20, `decisionsMade.md` 2026-12-16) — *New.* Compressing prose erases implicit perspective boundaries unless `"I"` is enforced at every encoding seam.

### High-Salience Seeds & Remote Associations
- **`fail-soft-requires-visible-diagnostics`:** Soft-fail resilience must never mean blind silence; emit redacted diagnostics and offer a live probe button.
- **`explicit-boundary-over-implied`:** Always re-check boundary invariants after compressing a spec, prompt, or skill.
- **`concurrent-drain-bounded-channels`:** Drain bounded channels concurrently via `tokio::join!` with dual bounds (`60s` idle / `180s` total cap). *REM link:* mirrors offline dreaming—expanding a context window cannot clear accumulating `DRAFT`s; it must drain via an isolated consolidation pass.
- **`blind-toggle-sidecar`:** Harden Layer 1 prompts/nudges standalone, then attach optional Layer 2 (`Compass`) to existing tail-only pipes so the primary LLM stays blind to the sidecar.
- **`shared-engine-two-shells`:** Put cognitive rules in one shared Rust core (`crustagent-core::memory`) wrapped by thin shells over separate DB files to prevent `SQLITE_BUSY` dual-writer contention.
- **`path-owner-audit-before-move`:** Before moving storage directories, grep raw `home.join(...)` consumers outside `BrainPaths`; keep primary path authoritative with a temporary legacy fallback.

### Contradictions Flagged
- **`Migration 006` collision:** Live `db.rs` already defines `006_permission_presets` and `007_automations`; `crustagent-memory` must use **Migration `008`**.
- **`Shallow mode` vs. `decisionsMade.md`:** `decision-log.md` is absent; pending user decision on retiring `decision-log.md` requirement.
- **`activeContext.md` stale baseline:** Points to `main` @ `92c8829`, `chore/dream-consolidation`, and root customization dirs instead of `chore/dream-2026-12-21` @ `9fe4868`, `~/.crustagent/agent/`, and `brain/conversations/<id>/` (update in `/wake`).
