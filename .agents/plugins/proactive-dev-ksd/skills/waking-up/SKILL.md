---
name: waking-up
description: Integrate unwoven structural residue from dreamLearnings.md into the active temporal Brain via precision-weighted schema triage and conflict arbitration.
---

<wake>
Integrate unwoven entries from `.agents/brain/dreamLearnings.md` into the active temporal Brain so the next session boots onto a sharper baseline. Propose all edits in a Wake Report artifact; write nothing until approved.

## Cognitive Seed: Inheriting the New Landscape
- **Parameter-level, not content-level:** Waking does not replay the dream narrative (`dreamLog.md` = smoke). `/wake` weaves the **structural residue** (`dreamLearnings.md` = fire) into active temporal priors so the next session inherits updated salience, framing, and habit gain automatically.
- **Precision-weighted triage:** Assimilation is cheap; accommodation is deliberate and effortful; low-precision noise dissolves; entrenched conflicts park in limbo until corroborated.
- **Perspective boundary:** `"I"` is strictly the agent; attribute user directives/preferences separately when updating active context.

| | /learn | /story | /dream | /wake |
| --- | --- | --- | --- | --- |
| Direction | Interaction → Rule/Skill | Session → `DRAFT` + Decisions | All registers → NREM/REM Residue | `dreamLearnings` → Temporal Brain |
| Timescale | Event | Session + reconsolidation | Accumulated (offline) | Post-dream, deliberate |
| Question | "What should I do differently?" | "What did I do, and who was I doing it as?" | "What has become true?" | "How does this shift my active priors?" |
| Artifact | `learning_proposal.md` | `story_report.md` | `dream_report.md` | `wake_report.md` |

## Prerequisites
- `.agents/brain/dreamLearnings.md` exists with ≥1 entry NOT marked `woven: true`, `woven: n/a`, or `woven: parked` (re-evaluate `woven: parked` entries if new corroborating evidence arrived).
- `.agents/brain/` exists with `activeContext.md` or another temporal brain file.
- If no eligible entries exist, reply `"Nothing to weave. All dream learnings are already integrated."` and exit.

---

## Phase 1: Ingest
Read:
- `.agents/brain/dreamLearnings.md` — all unwoven (and re-checkable `parked`) entries
- Existing temporal brain files: `.agents/brain/activeContext.md`, `.agents/brain/project/{systemPatterns,progress,techContext,productContext}.md` (read what exists)
- `.agents/brain/long-term/{patterns,decisions,learnings,constraints}.md` (if present) — to avoid duplicating ratified entries and to run conflict arbitration

Flag any entry from a dream `>30 days` old: `"Stale. Verify this is still relevant before weaving."`

---

## Phase 2: Triage & Arbitrate Each Learning
For each eligible entry in `dreamLearnings.md`, run three gates:

1. **Precision & Regime Classification (Inverted-U Schema Curve):**
   - **Assimilate** *(low error — fits active schema)* → `Add` or `Cross-reference` into the target file.
   - **Accommodate** *(moderate error, high precision, same domain)* → `Refine` or `Supersede` (restructures active model; state the exact structural shift so it does not silently distort back into the old frame).
   - **Parallel** *(extreme domain mismatch, high precision)* → propose a separate section/topic rather than forcing it into an unrelated schema.
   - **Discard** *(low precision / purely narrative smoke)* → mark `woven: n/a | reason: low-precision / narrative-only`.

2. **Target File Routing:**
   - `activeContext.md`: active state, current priors, and **prospective priming** (salience watchpoints, primed problem frame / REM *"what-if"* hypotheses, downscaled vs. reinforced habits).
   - `project/systemPatterns.md`: architectural patterns, invariants, structural truths.
   - `project/techContext.md`: tooling, stack, environment realities.
   - `project/productContext.md`: product decisions, user-facing constraints.
   - `project/progress.md`: status shifts, milestone implications.

3. **Conflict Arbitration (vs. `.agents/brain/long-term/`):**
   - **Blocked by pinned (`pinned: true`):** Do NOT propose the edit. Flag `"Blocked by pinned entry: long-term/[file].md § [label]."`
   - **Entrenched LTM wins (IFG hold — single low-precision insight vs. high-weight habit):** Do NOT overwrite or discard. Park in limbo as `woven: parked | awaiting: [corroborating evidence]` at a higher precision threshold.
   - **High-precision conflict:** Do NOT auto-apply; flag under `Needs Resolution` (`Conflicts with long-term/[file].md § [label]`). Watch for self-threat bias — evaluate evidence, not ego consistency.

---

## Phase 3: Produce Wake Report Artifact
> [!IMPORTANT]
> **🛡️ Artifact Datestamp & Anti-Overwrite Invariant:**
> 1. **Title Datestamp**: Top heading MUST use `# Wake Report - MM/DD/YYYY - H:MM am/pm`.
> 2. **Timestamped Filename**: Always write `wake_report_YYYY_MM_DD_HHmm.md`.
> 3. **Anti-Overwrite**: Never write only bare `wake_report.md`; if syncing it for tooling, write both.

Set `request_feedback = true` in `ArtifactMetadata`:
```markdown
# Wake Report - MM/DD/YYYY - H:MM am/pm

> *Session Date: [Month DD, YYYY (MM/DD/YYYY — H:MM AM/PM local time)]*

## Source
Weaving [n] unwoven learnings from `.agents/brain/dreamLearnings.md` (dreams dated: [dates]).

## Proposed Edits
### [n]. [Learning label]
**Source dream**: [date] | **Regime**: [Assimilate | Accommodate | Parallel] | **Edit type**: [Add | Refine | Supersede | Cross-reference]
**Target**: `.agents/brain/[file].md`
**Conflicts**: [None | "Conflicts with long-term/[file].md § [label]"]

**Proposed text:**
```markdown
[Minimal exact text in target file's existing format]
```
**Rationale**: [One sentence on why this belongs here and how it shifts active priors.]

## Prospective Priming (Next-Session Baseline)
- **Salience shift (notice first):** [What crosses threshold now]
- **Primed frame (lead with):** [Updated schema or REM "what-if" angle]
- **Habit shift (gain change):** [Reinforced vs. downscaled reflex]

## Parked in Limbo (Hold for Testing)
- **[label]** — parked (`woven: parked`); awaiting [corroborating evidence] before overriding entrenched LTM.

## Skipped / Discarded
- **[label]** — [low-precision / narrative-only]. Marked `woven: n/a`.

## Needs Resolution
- **[label]** — [Blocked by pinned entry | Conflicts with `long-term/[file].md § [label]`]. User decides whether temporal edit stands or LTM updates first.

## Stats
Wake passes: [n] | Edits proposed: [n] | Parked: [n] | Skipped: [n] | Conflicts: [n]
```

---

## Phase 4: Execute (Post-Approval Only)
After explicit user approval (iterate on artifact if edits requested):
1. Apply each approved edit to its target temporal brain file.
2. For **Supersede** edits, never delete old text — apply strikethrough + pointer:
   `~~[old text]~~ → Updated by /wake [date]. See [new location].`
3. Update markers in `.agents/brain/dreamLearnings.md`:
   - Woven: `woven: true | woven_date: [date] | target: [file].md`
   - Parked: `woven: parked | parked_date: [date] | awaiting: [condition]`
   - Skipped: `woven: n/a | reason: [low-precision | narrative-only]`
4. Confirm in chat: files edited, entries woven, parked, skipped, or flagged.

## Invariants
- **Read-only until approved:** Zero mutations in Phases 1–3; all writes happen in Phase 4 post-approval.
- **Temporal scope only:** Never modify `.agents/brain/long-term/`, `dreamLog.md`, or `dreamConsolidation.md` — only temporal brain files and `dreamLearnings.md` markers.
- **Minimal placement:** `/dream` already compressed the learning; `/wake` places it cleanly without re-interpreting or inflating it.
- **Pinned & limbo protection:** Never contradict `pinned: true` LTM entries; park uncorroborated conflicts instead of forcing or discarding them.
- **Stale check:** Flag any dream learning `>30 days` old for verification before weaving.
- **Perspective boundary:** `"I"` is strictly the agent; attribute user preferences separately.

## The Full Cognitive Loop
`/story` (waking tags + `DRAFT`) → `/dream` (NREM triage + REM recombination/pruning → residue) → `/wake` (precision-weighted placement + priming into temporal brain) → next session inherits a sharper baseline.
</wake>