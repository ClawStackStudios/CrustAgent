# Active Context

> Temporal working baseline updated by `/wake`. Last woven: 2026-12-21 (`Dream 2`).

## Active Branch & Baseline
- **Repo baseline:** ~~`main` @ `92c8829` (merged `feat/tooling-alignment`: `TOOL-01`–`TOOL-08`, `TOOL-03b` PTY, `UI-01`–`UI-06`).~~ → Updated by `/wake` 2026-12-21: `main` @ `9fe4868` (shipped Layer 1/2 Compass + Settings Test buttons, Dreamer deadlock/progress fixes, 3-phase `BrainInspector`, optimistic send + Copy, non-interactive background task routing, per-turn `update_steps`, `~/.crustagent/agent/` + `brain/conversations/<id>/` migration).
- **Active branch:** ~~`chore/dream-consolidation`.~~ → Updated by `/wake` 2026-12-21: `chore/dream-2026-12-21` (Dream 2 executed).
- **Open verification gap:** Live `tauri dev` pass still unverified by the agent across Settings **Test** buttons (`nvidia/nemotron-3.5-decision-8b:free` decode shape), `~/.crustagent/agent/` + `brain/conversations/<id>/` boot migration, `BrainInspector`, Dreamer `StepChecklistCard`, optimistic send/Copy, background task routing, and per-turn `update_steps`.

## Active Invariants (Pointers to Ratified LTM)
- **Read the live body before cutting or claiming** → `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming` (weight `7`).
- **Reuse existing seams before new schema or signatures** → `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn` (weight `11`).
- **Trust boundaries separate human authority from agent execution** → `long-term/constraints.md § Trust Boundary Separates Human Authority From Agent Autonomy` (weight `5`).
- **Keep code files under 300 LOC and nesting ≤ 3** → `long-term/patterns.md § Keep Code Files Under 300 LOC and Nesting at 3 or Less` (weight `3`).
- **Static green gates never prove runtime UI/OS behavior:** Separate build/test-verified claims from live-observed `tauri dev` truth.
- **Prune by correspondence, not coherence:** 4-layer lifecycle — `transcript_full.jsonl` immutable, `story.md` append-only, `Long-Term` cooling/superseding, `brain_forget` ephemeral noise only.
- **Silent soft-fails turn live outages into blind debugging:** Soft-fail resilience must emit redacted diagnostics and expose live probes — never drop saves or errors silently.
- **Bounded mpsc channels must be drained concurrently:** Drain `rx` while streaming (`tokio::join!`); raising timeouts never cures a channel deadlock.
- **Single-source path helpers must own every consumer:** Audit raw `home.join(...)` consumers outside `BrainPaths` before migrating storage directories.
- **Self/user source monitoring must be structural, not implied:** Enforce `"I"` strictly as the agent across encoding seams, especially after compressing prose.

## Operational Seeds
- **`mechanical-receipts-over-prose`:** Prefer deterministic checks (`code_metrics.py`, `tool_runs`, `evidence.py`) over prose claims of completion.
- **`online-promotion-offline-dream`:** Keep online task-grounded promotion with the waking agent and offline cross-corpus synthesis with isolated `dreamer`.
- **`exact-source-anchoring`:** Anchor claims and rebuttals to exact file bytes/quotes—including auditing my own prior phrasing first.
- **`standalone-frame-batching`:** Buffer arbitrary binary streams (e.g., PTY output) into standalone valid frames (~20ms base64) inside the producer thread.
- **`module-level-empty-constants`:** Always hoist `EMPTY_*` constants to module scope in Zustand v5 selectors (`?? []` loops at runtime despite green `tsc`).
- **`fail-soft-requires-visible-diagnostics`:** Emit redacted error snippets and expose live probe buttons so fail-soft paths never hide outages.
- **`explicit-boundary-over-implied`:** Re-audit boundary invariants (e.g., `"I"` vs. user) whenever compressing specs, prompts, or skills.
- **`concurrent-drain-bounded-channels`:** Use `tokio::join!` with dual bounds (`60s` idle / `180s` total cap) on bounded streaming channels.
- **`blind-toggle-sidecar`:** Harden Layer 1 standalone; plug optional Layer 2 (`Compass`) into existing tail-only pipes so the primary LLM stays blind to it.
- **`shared-engine-two-shells`:** Put shared memory rules in one Rust core (`crustagent-core::memory`) wrapped by thin shells over separate DB files (no dual-writer `SQLITE_BUSY`).
- **`path-owner-audit-before-move`:** Grep raw `home.join(...)` consumers before moving directories; keep primary path authoritative with temporary legacy fallback.

## Watchpoints
- **Bracketed `DRAFT` headings:** Standardize future `myStory.md` drafts as `## [YYYY-MM-DD] — DRAFT` so automated cold-boot counters never undercount unbracketed headings (Dream 1 caught `8` actual vs. `6` reported).
- **Accumulating patterns (2/3):** `module-level-empty-constants` and `source-monitoring-boundary` each need 1 more independent validation before promotion.
- **Modular code limits:** → Consolidated to `long-term/patterns.md § Keep Code Files Under 300 LOC and Nesting at 3 or Less` (weight: `3`, `2026-12-19`).
- **Migration numbering (`db.rs`):** `006_permission_presets` and `007_automations` already exist in `crates/crustagent-core/src/brain/db.rs` — `crustagent-memory` Phase 1 MUST use **Migration `008`** (`008_memory_graph`), not `006`.

## Prospective Priming
- **Salience shift (notice first):** Silent-drop paths (`Option<T>` missing from patch structs, `tracing::warn!`-only failures, swallowed decode bodies), raw `home.join(...)` bypasses, and unverified migration numbers before editing `db.rs`.
- **Primed frame (lead with):** One shared Rust core + thin shells (`crustagent-core::memory`, Migration `008`) over separate DB files; hard-won `long-term/` patterns checked before adding schema or compressing specs.
- **Habit shift (gain change):** Reinforce live-body reading and visible diagnostics; downscale assuming UI dropdowns fail before checking serde patch structs, or assuming `BrainPaths` is the sole path consumer.
