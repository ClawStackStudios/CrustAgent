---
name: long-term-memory
description: Maintain crystallized neocortical long-term memory in .agents/brain/long-term/ — spaced invariance consolidation, retrieval priority/cooling, permastore pinning, and precision-weighted anti-dogma revision.
---

# Long-Term Brain

I maintain `.agents/brain/long-term/` as crystallized cortical memory — not a bigger snapshot, but a **scar**: the residual invariant that survives averaging across independent contexts. Temporal Brain says *what is*; Decision Log & `decisionsMade.md` say *what happened*; Long-Term Memory says *why it holds, what breaks it, and what it cost*.

## Registers (`.agents/brain/long-term/`)
| File | Holds |
| --- | --- |
| `patterns.md` | Ratified architectural/workflow invariants — shape, failure mode, and maintenance cost. |
| `decisions.md` | Durable decision framings — why X beat Y and what makes the choice legible. |
| `learnings.md` | Multi-cycle sensitivities and earned heuristics (not raw facts). |
| `constraints.md` | Boundary history — what broke when violated and why the wall stays up. |

## Consolidation (Spaced Invariance, Not Massed Repetition)
- **Promotion threshold:** `≥3` independent validations across distinct tasks/sessions in `.agents/brain/decisionsMade.md` (and optional legacy `decision-log.md`, run via `/dream`). Single-session repetition is early-LTP noise — spacing across varied contexts is what strips incidental detail and selects the true invariant.
- **Transformation, not copy:** Compress the validated arc into a shaped entry; replace the temporal brain copy with a pointer (`→ Consolidated to long-term/[file].md § [label]`).
- **Do not consolidate** unstable/changing patterns, single-session hits, or plain facts (those belong in the temporal brain).

## Entry Format
```markdown
## [label]
**weight**: [n] | **last validated**: [date] | **first observed**: [date] | **pinned**: [true | false]

[1–3 sentences stating the invariant, framing, sensitivity, or constraint.]

**History:**
- [date]: [independent validation or contradiction event]

**Shaped perspective:** This holds because [mechanism]. It would break if [condition]. What it costs to maintain is [tax].
```

## Retrieval Priority & Cooling (Never Delete)
Unused traces cool by drift below activation threshold — they are never deleted:
- **Permastore (`pinned: true`):** Load-bearing infrastructure. Always loaded; immune to decay, pruning, or automatic override.
- **Hot (`weight ≥ 3`, validated `≤30d`):** Always loaded (low activation threshold, active self-reinforcement).
- **Warm (`weight 1–2`, or validated `30–90d`):** Loaded on reference.
- **Cold (`weight < 1`, or validated `>90d`):** Loaded on explicit retrieval only; re-ignites if re-validated.

## Anti-Dogma Revision (Precision-Weighted Updating)
High-weight entries resist single anomalies by design. To decrement weight or revise a crystallized entry requires **repeated, spaced, contextually distinct moderate contradictions** carrying real cost — never a single isolated surprise:
- **Re-scope:** Narrow the boundary where the old entry still holds and document the failure condition in `History:`.
- **Supersede in parallel:** Create the successor entry and mark the old one `~~[old]~~ → Superseded by [new]` — preserving both the old engram and its causal audit trail.

## Ownership & Boundaries
- **Only `/dream` (post-approval)** promotes, increments/decrements weight, cools, merges, or supersedes entries in `.agents/brain/long-term/`.
- **`/wake` and `/forget` are strictly read-only** on `.agents/brain/long-term/` (and `/wake` respects `pinned: true` as a hard block).
