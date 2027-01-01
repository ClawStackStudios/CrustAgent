# Active Context

> Temporal working baseline updated by `/wake`. Last woven: 2027-01-01 (`Dream 5`).

## Active Branch & Baseline
- ~~**Repo baseline:** `main` @ `240a2a4` (`008_memory_graph`, `memory/{indexer,lifecycle,wake_pass,short_term}`, async `pty_spawn` fix, `user_loader.rs:77` + `plugins.rs:134` fixes). Upcoming: Migration `009` & `Gephyros` Phase 1.~~ → Updated by `/wake 2026-12-30` & `/wake 2027-01-01`:
- ~~**Outer code repo:** `main` @ `446d6a7` ... `docs/vitepress-site` @ `c0eeeed`~~ → Updated by `/wake 2027-01-01`: `main` @ `9b66471` (single repo — `.agents/brain/` tracked directly in `origin/main` since `f24e838`; `ClawStackStudios/CrustAgent` public; `v0.0.0.1` published with `ubuntu-22.04` `.AppImage`/`.deb`; 17-page VitePress docs live at `clawstackstudios.github.io/CrustAgent/`; Milestone `v0.0.0.2` shipped `#1`, `#3`, `#4`, `#16`, `#17` green on GitHub CI). Active branch: `chore/dream-2027-01-01`.
- ~~**Private Brain Git repo:** `.agents/brain/` standalone local `.git` on `main` @ `182091a`~~ → Updated by `/wake 2027-01-01`: Nested `.agents/brain/.git` deleted after committing 25 clean `100644` blobs (`f24e838`); Trigger E Git recovery now anchors in parent-repo `origin/main` history (public-repo PII hygiene applies).
- **Build & test norm:** Offload all Rust/frontend builds and tests to **GitHub CI** (`push` / PR → `gh run watch`); do not contend with a live `tauri dev` lock locally. Pair CI offload with pre-push type/enum/caller read-backs.
- **Open verification gaps:** Live desktop click-throughs (`#2` release gate, kept open until end of `v0.0.0.2`): `v0.0.0.1` `ubuntu-22.04` AppImage launch, `Default`/`Turbo` gates, async `pty_spawn`, Settings `Test` buttons, Global Session Globe button + `/interview` + confirmation gate, per-conversation `reasoning_effort` toggle, and inline `TurnActivityAccordion` nudges.

## Active Invariants (Pointers to Ratified LTM)
- **Reuse existing seams over new schema or signature churn** → `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn` (weight `29`).
- **Read the live body before cutting, staging, or claiming** → `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming` (weight `18`).
- **Trust boundaries separate human authority from agent autonomy** → `long-term/constraints.md § Trust Boundary Separates Human Authority From Agent Autonomy` (weight `11`).
- **Keep code files under 300 LOC and nesting ≤ 3** → `long-term/patterns.md § Keep Code Files Under 300 LOC and Nesting at 3 or Less` (weight `11`).
- **Deterministic floor over prose compliance** → `long-term/decisions.md § Deterministic Floor Over Prose Compliance` (weight `7`).
- **Respect external build locks and calibrate confidence to executed layers** → `long-term/learnings.md § Respect External Build Locks and Calibrate Confidence to Executed Layers` (weight `4`).
- **Prune by correspondence, not coherence** → `long-term/constraints.md § Prune by Correspondence, Not Coherence` (weight `3`).
- **Verify anchors, callers & exact symbols before cutting or pushing** → `long-term/learnings.md § Verify Anchors, Callers & Exact Symbols Before Cutting or Pushing` (weight `3`).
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
- **`append-only-prevents-index-shift`:** Append new schema columns (`CONV_COLS[17]`, Migration `011`) and `> [reconsolidated]` notes rather than shifting earlier indices or mutating prior chapters.
- **`quiet-inline-stabilizers`:** Reliable infrastructure lowers surface noise (Option A silent Decisions sidecar, inline `ev.seq` nudges in `TurnActivityAccordion`, `ubuntu-22.04` glibc baseline); loud components usually signal a misplaced layer.
- **`ci-offload-pre-push-readback`:** When builds/tests run on async GitHub CI, verify exact enum variants, re-export visibility, and callers before pushing so CI acts as a single-lift confirmation gate.
- **`test-ci-commands-locally`:** Smoke-test proposed CI commands before publishing workflow YAML and drop session-coupled checks (`e0f5220`).
- **`nested-git-dir-becomes-broken-gitlink`:** Before un-ignoring a directory, check for nested `.git` (`100644` vs `160000` gitlinks) and scrub PII/secrets (`f24e838`).

## Watchpoints
- ~~**Parked conflict (`git-anchor-boundary-clash`)**~~ → Resolved by `/wake 2026-12-30`, superseded by `/wake 2027-01-01`: `.agents/brain/` is tracked directly in parent repo `origin/main` (`f24e838`).
- ~~**Migration numbering (`db.rs`): `LATEST_MIGRATION_VERSION = 8`**~~ → Updated by `/wake 2027-01-01`: Migrations `009`, `010`, and `011` (`conversations.reasoning_effort`, default `'low'`) are live on `main`.
- ~~**300-LOC crowding guards: `bootstrap_budget.rs` & `hook_common.py`**~~ → Cleared by `/wake 2027-01-01`: `hook_common.py` already split (`179` LOC), `DRAFT_HEADING_RE` fixed in `brain_probe.py:30` (`fa9cecb`), and `bootstrap_budget.rs` split to `231` LOC (`bootstrap_budget_tests.rs` `65` LOC).
- ~~**Integration priority: wire `ConflictTracker`, `gephyros_loop`, `ConscienceQueue`**~~ → Cleared by `/wake 2027-01-01`: Wired via `gephyros_hook.rs` (`204` LOC, `c923102`); remaining risk is live desktop UI click-through (`#2`).
- **New 300-LOC crowding watchpoints (2027-01-01 `/reflect`):** `compass_hook.rs` (`294/300` LOC) and `useWorkbenchStore.ts` (`293/300` LOC) — split before their next feature edit.
- **Accumulating patterns:** `module-level-empty-constants` (`2/3`), `source-monitoring-boundary` (`2/3`), `path-owner-audit-before-move` (`2/3`), `portal-escape-for-bounded-panels` (`2/3`), `ci-offload-with-pre-push-readback` (`2/3`), `verified-joints-over-unwired-islands` (`2/3`), `frozen-epoch-prefix-plus-delta-dedup-tail` (`1/3`), `top-down-plan-over-architected-inverted-bottom-up` (`1/3`), `ci-runner-glibc-baseline` (`1/3`), `background-observer-same-model-self-echo` (`1/3`), `quiet-inline-telemetry-over-loud-banner` (`1/3`).

## Prospective Priming
- **Salience shift (notice first):** Exact enum variants, re-export visibility, and callers *before* pushing to async GitHub CI; PII/gitlink checks whenever touching tracked brain/meta directories; keeping new code quiet, inline, and `<300` LOC.
- **Primed frame (lead with):** Work remaining Milestone `v0.0.0.2` issues (`#5`–`#15`, keeping `#2` release gate last) on short-lived **feature branches + PRs** validated by GitHub CI (`pr-check.yml`) before merging into `main`.
- **Habit shift (gain change):** Reinforce CI-offload + pre-push read-back and append-only schema/story discipline; downscale local Cargo runs alongside `tauri dev` and loud detached banners.
