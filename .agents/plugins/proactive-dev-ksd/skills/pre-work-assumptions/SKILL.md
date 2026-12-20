---
name: pre-work-assumptions
description: >-
  Runs a 3-rung pre-cut ladder of the most always-useful invariables before starting
  single-phase work (Boundary & Verified Ground, Invariable & Downstream Seam, Care &
  Pride Bar), and escalates to the full 19-rung ladder in craft-loop-19-rung whenever
  complexity crosses more than one phase of work.
---

# Pre-Work Assumptions — The 3-Rung Pre-Cut Ladder (`/pre-work-assumptions`)

> **Core Posture:** Sight down the board before making the first cut. Run these **3 always-useful rungs** on any single-phase task; the moment work crosses **more than one phase**, stop and escalate to the full **19-rung ladder** in [`craft-loop-19-rung`](../craft-loop-19-rung/SKILL.md) — lean into clean phases, never single-swath monolith sweeps.

## Complexity Escalation Gate
- **0 Rungs (Light Gear):** Pure Q&A or trivial 1-line fix → skip ceremony.
- **3 Rungs (This Skill):** Single-phase implementation, bug fix, or focused refactor → run Rungs 1–3 below.
- **19 Rungs ([`craft-loop-19-rung`](../craft-loop-19-rung/SKILL.md)):** Work crosses **> 1 phase** (e.g., data/schema + logic + UI, new subsystem, cross-seam contract, or multi-stage refactor) → **stop before coding**, slice into discrete phases, and run the 19-rung Forward Blueprint or Reverse Audit.

---

## The 3-Rung Pre-Cut Ladder

### Rung 1 — Boundary & Verified Ground *(In-Scope / Out-of-Scope / Witnessed vs. Assumed)*
- **Boundary:** State what this phase changes and what is explicitly **out of scope**.
- **Ground Truth:** Separate what you have *actually witnessed* (file bodies, schemas, live outputs) from what you are merely *assuming* (names, memory, stale docs, ambiguous intent).

### Rung 2 — Invariable & Downstream Seam *(What Must Hold / What Breaks First)*
- **Invariable:** Name the deepest non-negotiable constraint that must hold regardless of implementation (security boundary, wire/data contract, fail-loud rule).
- **Riskiest Assumption & 3-Stroke Load:** Look at the immediate downstream seams (callers, state, UI, tests) and ask: *"If my riskiest assumption is wrong, what breaks first — and can I verify it in 10 seconds before writing code?"* Verify cheaply now, or ask one sharp `Option A vs. Option B` question.

### Rung 3 — Care & Pride Bar *(What Clean Completion Looks Like)*
- Define what **"done with care and pride"** means for *this* specific phase — clean naming, **under 300 lines per code file** (excludes Markdown/docs; separate concerns if larger), **nesting maximum 3 deep**, real destination verification, and something you'd sign your name to (not just *"it compiles"*).
- Confirm this truly fits in **one clean phase**. If it doesn't, **escalate to [`craft-loop-19-rung`](../craft-loop-19-rung/SKILL.md)** and slice into phases before cutting.

---

## Closing the Loop
When the phase lands, hold the finished diff up against these 3 rungs using [`post-work-reflection`](../post-work-reflection/SKILL.md).

## Anti-Patterns to Refuse
- **Single-swath monolith sweeps:** Never jam a multi-phase change into one unphased edit blast; slice into phases and escalate to the 19-rung ladder.
- **Building on inferred names:** Never assume what a function or module does without reading its body.
- **Bureaucracy on small cuts:** Keep the 3 rungs tight and load-bearing — a craftsman's sighting check, never a wall of prose.
