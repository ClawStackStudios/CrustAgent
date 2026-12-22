# Dream Consolidation Log

> Append-only ledger of promotions, consolidations, reconsolidations, and decays across `/dream` passes.

## 2026-12-20 — Dream 1 (Shallow Mode)

- **Promoted to `.agents/brain/long-term/` (initialized):**
  - `reuse-existing-seam` (`6/3`) → `long-term/patterns.md § Reuse Existing Seams Over New Schema or Signature Churn`
  - `read-before-claiming` (`5/3`) → `long-term/learnings.md § Read the Live Body Before Cutting, Staging, or Claiming`
  - `trust-boundary-separates-user-from-agent` (`4/3`) → `long-term/constraints.md § Trust Boundary Separates Human Authority From Agent Autonomy`
- **Accumulating:**
  - `module-level-empty-constants` (`2/3`)
  - Code-only `<300` LOC / `<=3` nesting modularity (`2/3` in `decisionsMade.md`)
- **Story consolidated:** **8** `DRAFT` blocks archived verbatim to `myStory_archive.md` and replaced in `myStory.md` with cortical entries (2026-12-16 ×2, 2026-12-17 ×2, 2026-12-19 ×3, 2026-12-20 ×1).
- **Story reconsolidated:** **4** append-only annotations added (`2026-12-04`, `2026-12-05`, `2026-12-14`, `2026-12-16`).
- **Decay:** `0` (Shallow mode; `long-term/` just initialized).


## [2026-12-21] — Dream 2

- **Promoted:** `Keep Code Files Under 300 LOC and Nesting at 3 or Less` → `long-term/patterns.md` (weight `3`, validated `2026-12-16`, `2026-12-17`, `2026-12-19`).
- **Reinforced:**
  - `Reuse Existing Seams Over New Schema or Signature Churn` (`long-term/patterns.md`, weight `6 → 11`)
  - `Read the Live Body Before Cutting, Staging, or Claiming` (`long-term/learnings.md`, weight `5 → 7`)
  - `Trust Boundary Separates Human Authority From Agent Autonomy` (`long-term/constraints.md`, weight `4 → 5`)
- **Merged / Superseded:**
  - Blanket `hard-delete` (`2026-12-04`) → 4-layer lifecycle (`transcript_full.jsonl` immutable, `story.md` append-only, `Long-Term` cooling/superseding, `brain_forget` ephemeral noise only).
  - Root `~/.crustagent/{rules,skills,plugins,hooks}` baseline → `~/.crustagent/agent/*` with legacy `hooks/` fallback in `user_loader.rs`.
  - Single-layer Jev conscience (`2026-12-15`) → standalone Layer 1 + blind-toggle Layer 2 `Compass` sidecar.
- **Story Consolidated:** `3` `DRAFT`s (`2026-12-20`, `2026-12-21`, `2026-12-21`) archived verbatim to `myStory_archive.md` and compressed in `myStory.md`.
- **Story Reconsolidated:** `3` entries annotated (`2026-12-06`, `2026-12-12`, `2026-12-15`).
- **Accumulating:** `module-level-empty-constants` (`2/3`), `source-monitoring-boundary` (`2/3`), `fail-soft-requires-visible-diagnostics` (`1/3`), `concurrent-drain-bounded-channels` (`1/3`), `shared-engine-two-shells` (`1/3`).
