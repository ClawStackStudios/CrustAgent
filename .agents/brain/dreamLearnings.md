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

## Dream 3 Structural Residue — 2026-12-24

### Invariants
- **`deterministic-floor-over-prose`** (promoted → `long-term/decisions.md`, weight `4`): Code hooks (`GIT_CONFIG_*`, `hook_common.py`, `code_metrics.py`, `task_evidence.rs`, `test_brain_contract.py`) hold invariants that prose prompts silently drop under compaction or haste. `[woven: active]`
- **`prune-by-correspondence-not-coherence`** (promoted → `long-term/constraints.md`, weight `3`): Age + consolidation (`Trigger E`) may silence chapters without erasing negative lessons; breaks if the underlying Git recovery anchor is missing. `[woven: active]`

### Seeds & Remote Associations
- **`opaque-receipt-blind-isolation`** — Returning a confirmation artifact quoting every forgotten entry defeats active forgetting by re-injecting dead weight into the waking parent. Autonomous execution on an isolated branch returning only an opaque count receipt preserves both cognitive isolation and human auditability. *REM link:* exact mirror of blind-toggle `Compass` keeping the primary LLM blind to sidecar deliberations. `[woven: active]`
- **`tail-blindness-secondary-consumers`** — Three separate defects (`E0061` in `persistent_shell.rs` tests, `user_loader.rs:77` allowlist rejection, `plugins.rs:134` stale `${PLUGIN_DATA}`) lived in secondary consumers outside the primary code path. Whenever widening a signature or moving a directory, read the `#[cfg(test)]` tail and grep allowlists/template strings before running tests. `[woven: active]`
- **`git-anchor-boundary-clash`** — Public launch hygiene gitignored `.agents/brain/` to keep personal memory out of the public repo, but `Trigger E` / `forgetter` / `remembering` assume `.agents/brain/` is tracked in Git for branch isolation and `git show` recovery. Public cleanliness and private local history need separate storage boundaries, not a shared `.git` index. `[woven: true | woven_date: 2026-12-30 | target: activeContext.md — resolved via standalone .agents/brain/.git]`
- **`measured-surface-beats-broad-scrub`** — Measuring actual tracked surface (`4` public lines vs. `60` tracked `.agents/` files) converted an intimidating clean-room rewrite debate into a surgical 4-line edit plus `.gitignore`. Always measure blast radius before scoping cleanup or rewrites. `[woven: active]`
- **`evidence-anchored-readiness-calibration`** — Anchoring launch readiness to concrete blockers (`LICENSE`, CI, version drift, `14` dirty files, raw git history) produced an honest `70–75%` estimate instead of echoing the user's `~85%` impression. Always name unrun gates alongside the number. `[woven: active]`

### Contradictions Logged
- **`.agents/brain/` gitignored (`2026-12-24`) vs. `forgetter`/`Trigger E`/`remembering` assuming Git-tracked `.agents/brain/` (`2026-12-23`)** → Resolved via Option A: private local `.git` inside `.agents/brain/` while gitignored in parent repo. `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`
- **`008_memory_graph` already live in `db.rs` vs. `362ed508` 5-column delta spec** → Resolved forward-only as **Migration `009`** (`ALTER TABLE` + `memory_fts` rebuild). `[woven: active]`
- **`fitAddon.fit()` WebKitGTK guard vs. `pub fn pty_spawn` sync-Tokio crash** → Merged/superseded by confirmed sync-Tokio IPC root cause. `[woven: superseded]`
- **Draft prose `"five unconsolidated drafts"` vs. actual `6`** → Superseded (6 drafts consolidated in Dream 3). `[woven: superseded]`

### Depotentiated Mechanical Checks
- Read `#[cfg(test)]` tails before widening signatures; replace control chars with spaces (`.map`) rather than stripping (`.filter`); declare Tokio-spawning Tauri commands `async`; grep migrated names inside allowlists and templates; split `hook_common.py` (`293/300` LOC) before next edit. `[woven: active]`


## Dream 4 — 2026-12-30 (19:46 PST)

> woven: true | woven_date: 2026-12-30 | target: activeContext.md

### Invariants & Seeds
- **`frozen-epoch-prefix-plus-delta-dedup-tail`** — Freeze `messages[0]` per compaction epoch inside `LoopEngine` (`prefix_cache.rs`) and move mutable session state (`story.md` orbit, `active_artifacts`) into `<ADDITIONAL_METADATA>`, emitting only when its hash changes. REM twin of neocortical/hippocampal memory split. `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`
- **`controlled-escape-hatch-preserves-wall`** — When a bounding container cramps or blocks legitimate work, do not disable the container's invariant; lift the element through a narrow, explicit escape hatch (`createPortal(..., document.body)` for clipped menus/drawers; enum-restricted `brain_core_file` for `~/.crustagent/` identity files). `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`
- **`floor-and-live-joint-before-chrome`** — Prove the minimal file/prompt/IPC floor and wire one live end-to-end joint before building Settings chrome or accumulating unwired bench-tested islands (`gephyros_loop`, persistent `ConflictTracker`, `ConscienceQueue`). `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`
- **`unique-context-anchor-before-edit`** — Anchor every `edit_file` target to its enclosing function/block and grep all callers before narrowing any shared component signature (`ProjectTree.tsx`, `policy.rs`, `AllowedDirsEditor`). `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`

### Contradictions Logged
- **Parked conflict `git-anchor-boundary-clash` (Dream 3) vs. live dual-Git-repo setup (`.agents/brain/` standalone `.git` while gitignored in parent repo)** → Resolved/Superseded via Option A; clear from `activeContext.md` Watchpoints on `/wake`. `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`
- **Cold-Boot Brief `4 unconsolidated DRAFT(s)` vs. `7` actual unconsolidated `DRAFT` blocks in `myStory.md`** → Three drafts omitted brackets (`## YYYY-MM-DD — DRAFT`); all 7 consolidated here, and `hook_common.py` regex needs optional brackets (`\[?\d{4}-\d{2}-\d{2}\]?`) when split from `293/300` LOC. `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`
- **Misplaced `**Shaped perspective:**` in `long-term/constraints.md` (line 30)** → Repaired back under `Trust Boundary Separates Human Authority From Agent Autonomy`. `[woven: n/a | reason: already repaired in Dream 4 Phase 4 (182091a)]`
- **`activeContext.md` stale baseline (`2026-12-24`, `main @ 240a2a4`) vs. live repo (`main @ 446d6a7`, `docs/vitepress-site @ c0eeeed`)** → Supersede on `/wake`. `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`
- **`2026-12-25` unwired-islands scope (`memory::*` + `Gephyros`) vs. `446d6a7`** → `memory::*` is now wired into `LoopEngine`; narrow remaining watchpoint strictly to `gephyros_loop`, persistent `ConflictTracker`, and `ConscienceQueue`. `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`

### Depotentiated Mechanical Checks
- Default `Confidence` to `medium` without live UI/runtime observation and `low` when uncompiled; anchor every `edit_file` target to its enclosing function; grep callers before removing props; use `createPortal` for floating overlays; read live `policy.rs`/UI before updating docs; prove the floor before Settings chrome; split `bootstrap_budget.rs` (`295/300` LOC) and `hook_common.py` (`293/300` LOC) before next feature edits. `[woven: true | woven_date: 2026-12-30 | target: activeContext.md]`


## Dream 5 — 2027-01-01 (Structural Residue)

### Invariants
- **Offload Rust builds/tests to GitHub CI; never contend with a live `tauri dev` lock** — Local `cargo test` collided with `tauri dev` and hit 8 `/tmp` `ENOSPC` panics (`2026-12-31 15:57`); breaks if CI workflows drift from local commands or go untested before pushing. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- **Verify exact enum variants, visibility, and callers before pushing to CI** — Async CI turns unverified symbol assumptions into red runs (`70fa692` → `c923102`), while pre-push read-backs carried `#17`, `#3`, and `#4` green on the first push. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- **Reuse existing relational seams and append schema columns rather than shifting indices** — `CONV_COLS[17]` (`Migration 011`) and reserved `~/.crustagent/global/` (`SchemaMode::GlobalMeta`) avoided `ON DELETE CASCADE` table rebuilds and silent row-index swaps. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- **Keep safety/consent observers quiet, opt-in, and wall-bounded** — Option A (`classifier_model_id` only), inline `ev.seq` nudges in `TurnActivityAccordion`, and `SchemaMode::GlobalMeta` hard blocks preserve `$0` surprise spend and low UI noise. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- **Build Linux release bundles on an older glibc baseline (`ubuntu-22.04`)** — `ubuntu-latest` (`GLIBC_2.42/2.43`) broke AppImage launch on stable Linux desktops; older build-time glibc runs forward safely. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`

### High-Salience Seeds & Remote Associations
- **`append-only-prevents-index-shift`**: Appending `reasoning_effort` at `CONV_COLS[17]` mirrors appending `> [reconsolidated]` notes instead of editing earlier `myStory.md` prose; both protect downstream readers assuming prior positions stayed put. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- **`quiet-inline-stabilizers`**: Option A Decisions sidecar (`gephyros_hook.rs`), inline `ev.seq` nudges in `TurnActivityAccordion`, and `ubuntu-22.04` pinning share one physics: reliable infrastructure lowers surface noise until it disappears into working flow. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- **`ci-offload-pre-push-readback`**: Reading exact type definitions, re-export visibility, and callers before pushing turns async GitHub CI from a debug loop into a single-lift confirmation gate. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- **`test-ci-commands-locally`**: Testing proposed CI commands locally exposed dot-path import errors and active-session coupling before publishing workflows (`e0f5220`). `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- **`nested-git-dir-becomes-broken-gitlink`**: Always verify tracked mode (`100644` vs `160000`) and secret/PII greps before pushing newly un-ignored trees (`f24e838`). `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`

### Contradictions (For `/wake` Triage)
- `activeContext.md:8,38` (`standalone private .agents/brain/.git`) vs. live repo (`f24e838`: tracked directly in parent repo `origin/main`). → **Prune/Supersede**. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- `activeContext.md:40,45` (`hook_common.py` `293/300` LOC + `DRAFT` regex watchpoint) vs. Issue #3 (`fa9cecb`: `hook_common.py` at `179` LOC; `DRAFT_HEADING_RE` fixed in `brain_probe.py:30`; `bootstrap_budget.rs` split to `231` LOC). → **Prune/Supersede**. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- `activeContext.md:42` (`ConflictTracker` throwaway / `ConscienceQueue` unwired) vs. Issue #1 (`70fa692`/`c923102`: `gephyros_hook.rs` wired). → **Merge (Narrow)**. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
- Local stacked-verification reflex vs. GitHub CI offload norm (`2026-12-31 15:57`). → **Merge**. `[woven: true | woven_date: 2027-01-01 | target: activeContext.md]`
