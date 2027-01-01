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

## Dream 3 — 2026-12-24 (21:40 PST)

- **Mode:** Full (`46` entries in `decisionsMade.md`; `long-term/` `4/4` after `brain_init.py` scaffolded `decisions.md`).
- **Promotions (2):**
  - `Deterministic Floor Over Prose Compliance` → `long-term/decisions.md` (weight `4`)
  - `Prune by Correspondence, Not Coherence` → `long-term/constraints.md` (weight `3`)
- **Reinforcements (4):**
  - `Reuse Existing Seams Over New Schema or Signature Churn` (`long-term/patterns.md`): `11 → 20`
  - `Read the Live Body Before Cutting, Staging, or Claiming` (`long-term/learnings.md`): `7 → 11`
  - `Keep Code Files Under 300 LOC and Nesting at 3 or Less` (`long-term/patterns.md`): `3 → 4`
  - `Trust Boundary Separates Human Authority From Agent Autonomy` (`long-term/constraints.md`): `5 → 6`
- **Decay:** `0` cooling, `0` cold.
- **Merged / Superseded (4):**
  - `memory/SKILL.md` direct LTM promotion & bare `brain/` paths → flat `.agents/brain/` 6-pillar split
  - Dream 2 `decision-log.md` prerequisite ambiguity → 12-file Core Brain Contract
  - `fitAddon.fit()` WebKitGTK crash hypothesis → `pub async fn pty_spawn` sync-Tokio fix (`240a2a4`)
  - Inline `Migration 008` delta assumption → forward-only `Migration 009`
- **Story:** `6` `DRAFT`s archived verbatim to `myStory_archive.md` and compressed into cortical entries in `myStory.md`; `3` reconsolidation annotations appended (`2026-12-19`, `2026-12-20`, `2026-12-21`).
- **Parked conflict:** `.agents/brain/` gitignored (`2026-12-24`) vs. `forgetter`/`Trigger E`/`remembering` Git-anchor assumption (`2026-12-23`).


## Dream 4 — 2026-12-30 (19:46 PST)

- **Mode:** Full (`68` entries in `decisionsMade.md` + `1` calibration note; `22` new since Dream 3; `long-term/` `4/4`).
- **Promotions (1):**
  - `Respect External Build Locks and Calibrate Confidence to Executed Layers` → `long-term/learnings.md` (weight `3`)
- **Reinforcements (5):**
  - `Reuse Existing Seams Over New Schema or Signature Churn` (`long-term/patterns.md`): `20 → 25`
  - `Keep Code Files Under 300 LOC and Nesting at 3 or Less` (`long-term/patterns.md`): `4 → 9`
  - `Read the Live Body Before Cutting, Staging, or Claiming` (`long-term/learnings.md`): `11 → 14`
  - `Trust Boundary Separates Human Authority From Agent Autonomy` (`long-term/constraints.md`): `6 → 9`
  - `Deterministic Floor Over Prose Compliance` (`long-term/decisions.md`): `4 → 6`
- **Decay:** `0` cooling, `0` cold (`Prune by Correspondence, Not Coherence` warm at `weight 3`, breaking condition closed by `.agents/brain/.git`).
- **Merged / Superseded (4):**
  - Parked conflict `git-anchor-boundary-clash` → Resolved by standalone `.agents/brain/.git`
  - Misplaced `**Shaped perspective:**` in `long-term/constraints.md` → Relocated under `Trust Boundary Separates Human Authority From Agent Autonomy`
  - Unbracketed `DRAFT` headings (`2026-12-28` ×2, `2026-12-30` #2) → Standardized & flagged for `hook_common.py` regex fix
  - `2026-12-25` unwired-islands scope → Narrowed to `gephyros_loop`, persistent `ConflictTracker`, and `ConscienceQueue` (`memory::*` wired in `446d6a7`)
- **Story:** `7` `DRAFT`s archived verbatim to `myStory_archive.md` and compressed into cortical entries in `myStory.md`; `3` reconsolidation annotations appended (`2026-12-19`, `2026-12-23`, `2026-12-24`).
- **Accumulating:** `module-level-empty-constants` (`2/3`), `source-monitoring-boundary` (`2/3`), `path-owner-audit-before-move` (`2/3`), `portal-escape-for-bounded-panels` (`2/3`), `unique-context-anchor-before-edit` (`2/3`), `verified-joints-over-unwired-islands` (`1/3`), `frozen-epoch-prefix-plus-delta-dedup-tail` (`1/3`), `top-down-plan-over-architected-inverted-bottom-up` (`1/3`).


## Dream 5 Consolidation — 2027-01-01

- **Promoted:** `Verify Anchors, Callers & Exact Symbols Before Cutting or Pushing` (`weight: 3`) → `long-term/learnings.md`
- **Reinforced:**
  - `Reuse Existing Seams Over New Schema or Signature Churn`: `25 → 29` (`long-term/patterns.md`)
  - `Read the Live Body Before Cutting, Staging, or Claiming`: `14 → 18` (`long-term/learnings.md`)
  - `Trust Boundary Separates Human Authority From Agent Autonomy`: `9 → 11` (`long-term/constraints.md`)
  - `Keep Code Files Under 300 LOC and Nesting at 3 or Less`: `9 → 11` (`long-term/patterns.md`)
  - `Deterministic Floor Over Prose Compliance`: `6 → 7` (`long-term/decisions.md`)
  - `Respect External Build Locks and Calibrate Confidence to Executed Layers`: `3 → 4` (`long-term/learnings.md`)
- **Story consolidated:** `3` raw `DRAFT`s (`2026-12-31` ×2, `2027-01-01`) archived verbatim to `myStory_archive.md` and replaced in `myStory.md`.
- **Story reconsolidated:** `4` append-only `> [reconsolidated 2027-01-01]` notes (`2026-12-24` ×2, `2026-12-25`, `2026-12-28`).
- **Superseded / Narrowed:** standalone `.agents/brain/.git`, `hook_common.py` / `bootstrap_budget.rs` watchpoints, unwired `ConflictTracker`/`ConscienceQueue`, and local-cargo-first reflex.
