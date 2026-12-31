# Active Context

> Temporal working baseline updated by `/wake`. Last woven: 2026-12-30 (`Dream 4`).

## Active Branch & Baseline
- ~~**Repo baseline:** `main` @ `240a2a4` (`008_memory_graph`, `memory/{indexer,lifecycle,wake_pass,short_term}`, async `pty_spawn` fix, `user_loader.rs:77` + `plugins.rs:134` fixes). Upcoming: Migration `009` & `Gephyros` Phase 1.~~ → Updated by `/wake 2026-12-30`:
- **Outer code repo:** `main` @ `446d6a7` (Migration `009` + `010`, `Gephyros` Phases 1–2, UI redesign + Archive view, Anatomical Brain + `MemoryRiver`, Global Identity Quartet `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` + `/interview`, 2-mode `Default`/`Turbo` permissions, `memory_search`/`memory_get` + shared `render_memory_index()` + `prefix_cache.rs` frozen-epoch KV cache, reconciled root docs). Active feature branch: `docs/vitepress-site` @ `c0eeeed` (14-page VitePress site, `npm run docs:build` green, not yet merged to `main`).
- **Private Brain Git repo:** `.agents/brain/` standalone local `.git` on `main` @ `182091a` (gitignored by parent repo; `12/12` Core Brain Contract complete; `myStory.md` consolidated with `0` pending `DRAFT`s).
- **Open verification gaps:** Live browser check of `npm run docs:dev` + desktop `npm run build` post-`vitepress` install; live `tauri dev` click-through for 2-mode `Default`/`Turbo` gates, async `pty_spawn`, Settings `Test` buttons, `agent/` migration, and `git_attribution` UI.

## Active Invariants (Pointers to Ratified LTM)
- **Reuse existing seams over new schema or signature churn** → `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn` (weight `25`).
- **Read the live body before cutting, staging, or claiming** → `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming` (weight `14`).
- **Trust boundaries separate human authority from agent autonomy** → `long-term/constraints.md § Trust Boundary Separates Human Authority From Agent Autonomy` (weight `9`).
- **Keep code files under 300 LOC and nesting ≤ 3** → `long-term/patterns.md § Keep Code Files Under 300 LOC and Nesting at 3 or Less` (weight `9`).
- **Deterministic floor over prose compliance** → `long-term/decisions.md § Deterministic Floor Over Prose Compliance` (weight `6`).
- **Prune by correspondence, not coherence** → `long-term/constraints.md § Prune by Correspondence, Not Coherence` (weight `3`).
- **Respect external build locks and calibrate confidence to executed layers** → `long-term/learnings.md § Respect External Build Locks and Calibrate Confidence to Executed Layers` (weight `3`).
- **Static green gates never prove runtime UI/OS behavior:** Separate build/test-verified claims from live-observed `tauri dev` / browser truth.

## Operational Seeds
- **`opaque-receipt-blind-isolation`:** Isolated sidecars/subagents (`forgetter`, `Compass`) return opaque counts or thresholded signals — never raw discarded dumps into parent working memory.
- **`tail-blindness-secondary-consumers`:** Read `#[cfg(test)]` tails before widening signatures; grep allowlists and template strings when moving directories.
- **`deterministic-floor-over-prose`:** Put invariants that fail under compaction or haste into code hooks/tests, never polite prose rules.
- **`measured-surface-beats-broad-scrub`:** Measure exact tracked blast radius before scoping cleanup or rewrites.
- **`evidence-anchored-readiness-calibration`:** Anchor readiness numbers to concrete blockers and name unrun verification gates honestly.
- **`module-level-empty-constants`:** Hoist `EMPTY_*` constants to module scope in Zustand v5 selectors (`?? []` loops at runtime).
- **`fail-soft-requires-visible-diagnostics`:** Emit redacted error snippets and live probe buttons so soft-fail paths never hide outages.
- **`concurrent-drain-bounded-channels`:** Use `tokio::join!` with dual bounds (`60s` idle / `180s` total cap) on bounded streaming channels.
- **`shared-engine-two-shells`:** Put shared memory rules in `crustagent-core::memory` wrapped by thin shells over separate DB files.
- **`auto-evict-settled-fail-loud-locked`:** Auto-evict oldest non-pinned completed/superseded focus slot; fail loud if all 4 Cowan chunks are locked.
- **`frozen-epoch-prefix-plus-delta-dedup-tail`:** Freeze `messages[0]` per compaction epoch (`prefix_cache.rs`) and emit mutable session state (`story.md` orbit, `active_artifacts`) in `<ADDITIONAL_METADATA>` only when its hash changes.
- **`controlled-escape-hatch-preserves-wall`:** Lift cramped or boundary-blocked elements through a narrow escape hatch (`createPortal(..., document.body)` for clipped menus/drawers; enum-restricted `brain_core_file` for `~/.crustagent/` identity files) instead of weakening container or security walls.
- **`floor-and-live-joint-before-chrome`:** Ship the minimal file/prompt/IPC floor and wire one live end-to-end joint before building Settings chrome or accumulating unwired bench-tested modules.
- **`unique-context-anchor-before-edit`:** Anchor every `edit_file` target to its enclosing function/block and grep all callers before narrowing any shared component signature or updating docs against live `policy.rs`/UI.

## Watchpoints
- ~~**Parked conflict (`git-anchor-boundary-clash`)**~~ → Resolved by `/wake 2026-12-30`: Option A is live (`.agents/brain/` runs as its own standalone private `.git` repo while remaining gitignored in the parent repo).
- ~~**Migration numbering (`db.rs`): `LATEST_MIGRATION_VERSION = 8`**~~ → Updated by `/wake 2026-12-30`: Migrations `009` and `010` are now live on `main`.
- **300-LOC crowding guards:** `bootstrap_budget.rs` (`295/300` LOC) and `hook_common.py` (`293/300` LOC) — split both before next feature edit; when splitting `hook_common.py`, update its `DRAFT` scanner regex to accept optional brackets (`\[?\d{4}-\d{2}-\d{2}\]?`).
- **Accumulating patterns:** `module-level-empty-constants` (`2/3`), `source-monitoring-boundary` (`2/3`), `path-owner-audit-before-move` (`2/3`), `portal-escape-for-bounded-panels` (`2/3`), `unique-context-anchor-before-edit` (`2/3`), `verified-joints-over-unwired-islands` (`1/3`), `frozen-epoch-prefix-plus-delta-dedup-tail` (`1/3`), `top-down-plan-over-architected-inverted-bottom-up` (`1/3`).
- **Integration priority (narrowed from `2026-12-25` — `memory::*` is now wired into `LoopEngine` in `446d6a7`):** Wire persistent `ConflictTracker` (currently throwaway `ConflictTracker::new()` per call in `compass_hook.rs`), `gephyros_loop`, and `ConscienceQueue` into live `LoopEngine`, plus complete the pending live `tauri dev` and VitePress browser checks.

## Prospective Priming
- **Salience shift (notice first):** Enclosing function anchors before every `edit_file`, caller greps before prop removal, `createPortal` for overlays inside `overflow-y-auto` panels, live `policy.rs`/UI reads before doc edits, and `293–295` LOC crowding in `hook_common.py` / `bootstrap_budget.rs`.
- **Primed frame (lead with):** Merge and live-verify `docs/vitepress-site` (`c0eeeed`), then wire remaining `Gephyros` islands (`gephyros_loop`, persistent `ConflictTracker`, `ConscienceQueue`) into `LoopEngine` one live joint at a time.
- **Habit shift (gain change):** Reinforce bottom-up floor-first slicing, narrow escape hatches, and execution-calibrated `Confidence` (`medium` without live UI/runtime, `low` when uncompiled); downscale top-down chrome planning and loose `edit_file` targets.
