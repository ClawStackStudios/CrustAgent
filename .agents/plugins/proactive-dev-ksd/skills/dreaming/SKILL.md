---
name: dreaming
description: Run a two-stage (NREM → REM) memory consolidation pass over the temporal Brain, Decision Log, Story, and Long-Term Memory.
---

<dream>
Run an offline consolidation pass over `.agents/brain/` registers (temporal Brain, Decision Log, Story, and Long-Term Memory). Produce a Dream Report artifact for user review; write nothing until approved.

> **Sub-Agent Invocation**: Invoke the **Dreamer** 🌙 sub-agent (`dreamer`) to run Phases 1–3 in isolation and return `dream_report.md`. If `dreamer` is not already registered in `<subagents>`, define it on-the-fly via `define_subagent` (read-only) using the bundled prompt at [`../../agents/dreamer/agent.md`](../../agents/dreamer/agent.md). Otherwise execute Phases 1–3 inline.

## Cognitive Seed: NREM Archivist → REM Editor
- **Order is load-bearing:** NREM (Pass 2A) runs faithful replay, competitive down-selection, conflict tagging, and `DRAFT` → cortical transfer *first*. REM (Pass 2B) runs decoupled on those consolidated schemas for remote association, emotional depotentiation, and merge/pruning.
- **Smoke vs. Fire:** The associative narrative (`dreamLog.md`) is transient scaffolding (*smoke*). The structural residue — weight deltas, seeds, merged/pruned schemas, `dreamLearnings.md`, and consolidated/reconsolidated `myStory.md` — is the *fire* `/wake` integrates.
- **Perspective boundary:** `"I"` is strictly the agent; never collapse user directives or preferences into agent habits.

## Prerequisites
- `.agents/brain/` exists with ≥1 active register: `.agents/brain/activeContext.md` **OR** `.agents/brain/myStory.md` (with `DRAFT` entries or `≥3` consolidated entries).
- Optional registers (read if present): `.agents/brain/decisionsMade.md`, optional legacy `.agents/brain/decision-log.md`, and `.agents/brain/long-term/{patterns,decisions,learnings,constraints}.md`.
- **Shallow mode:** If the combined entry count across `.agents/brain/decisionsMade.md` (and optional legacy `decision-log.md`) is `<3`, skip promotion gate and decay scan (story consolidation/reconsolidation still run if `myStory.md` qualifies). Note in report.
- If nothing qualifies, reply `"Nothing to dream about yet."` and exit.

---

## Phase 1: Ingest (Honor Waking Tags)
Read all existing core registers in `.agents/brain/` (`activeContext.md`, `myStory.md`, `decisionsMade.md`, optional legacy `decision-log.md`, and `.agents/brain/long-term/{patterns,decisions,learnings,constraints}.md`).
Build a model of current state, timeline, episodic choices, autobiographical arcs, and ratified LTM. Treat waking tags from `/story` (`salience 3`, `Violates`/`Novel`, `negative`/`mixed` valence) and recent activity (`last 7 days = 2×`) as pre-sleep priority marks.

---

## Phase 2A: NREM — Slow-Wave Archivist (Fidelity & Triage)
Operate on raw/waking-tagged registers for high-fidelity sorting:
1. **Competitive down-selection (Salience & Decay):** Scale unpinned traces down proportionally; circuits reinforced across `≥2` files/sessions, active decisions, or waking `salience 3` stay **hot** (reinforce). In LTM (skip `pinned: true`): no refs + `30–90d` → **cooling**; `>90d` → **cold**.
2. **Invariant extraction:** Identify load-bearing truths that hold regardless of current state.
3. **ACC conflict detection:** Where files disagree or a newer trace contradicts an older belief/pattern, tag the weaker competitor for REM resolution (`Merge` vs. `Prune`).
4. **Promotion gate:** Count independent validations across `.agents/brain/decisionsMade.md` (and optional legacy `decision-log.md`, skipping `pinned: true`): `≥3` → **promotable**; `<3` → **accumulating** (note weight).
5. **Story consolidation (`DRAFT` → Cortical):** Per `../story/SKILL.md` Phase 2b, compress each `## [YYYY-MM-DD] — DRAFT` in `myStory.md` into `150–400` words (strip file/line/tool noise; keep causal chain, felt reasons, failures, pattern links; over-represent `negative`/`mixed` valence) and queue raw draft verbatim for `myStory_archive.md`.

---

## Phase 2B: REM — Editor (Decoupled Recombination & Pruning)
Decouple from raw session/tool logs; operate *only* on consolidated schemas + Long-Term Memory:
1. **Permissive remote association (PFC offline):** Link distant patterns across domains that waking logic kept apart; surface genuinely novel structural connections.
2. **Emotional depotentiation ("overnight therapy"):** Re-encode `negative`/`mixed` failures *without* stress or defensive framing — keep the structural constraint, strip the distress/self-blame.
3. **Refine, Rescue, Merge-or-Prune:**
   - **Refine:** Compress each high-salience item into a `2–4` sentence falsifiable, source-referenced seed (`seed: [MindSeed name]` if applicable).
   - **Rescue:** Protect freshly waking-tagged `salience 3` traces from downscaling.
   - **Merge or Prune losers:** For each ACC-tagged contradiction, either **Merge** the valid kernel of the old belief into a sharper scoped schema (partial-truth integration: *"X fails under condition Y"*) or **Supersede/Prune** (strikethrough + pointer; never delete from LTM).
4. **Story reconsolidation (`≥3` consolidated entries):** Per `../story/SKILL.md` Phase 6, propose `≤1` append-only `> [reconsolidated YYYY-MM-DD]` annotation (`1–3` sentences) per shifted entry.
5. **Dream narrative (epiphenomenon):** Write `100–250` words of first-person, present-tense associative prose — patterns "seen," contradictions as "tensions," invariants as "things that held."

---

## Phase 3: Produce Dream Report Artifact
> [!IMPORTANT]
> **🛡️ Artifact Datestamp & Anti-Overwrite Invariant:**
> 1. **Title Datestamp**: Top heading MUST use `# Dream Report - MM/DD/YYYY - H:MM am/pm`.
> 2. **Timestamped Filename**: Always write `dream_report_YYYY_MM_DD_HHmm.md`.
> 3. **Anti-Overwrite**: Never write only bare `dream_report.md`; if syncing it for tooling, write both.

Set `request_feedback = true` in `ArtifactMetadata`:
```markdown
# Dream Report - MM/DD/YYYY - H:MM am/pm

> *Session Date: [Month DD, YYYY (MM/DD/YYYY — H:MM AM/PM local time)]*

## Mode
[Full | Shallow — if shallow: "Decision Log has [n] entries (< 3). Promotion and decay skipped."]

## The Dream (Epiphenomenon)
[100–250 word associative narrative. First person, present tense.]

## Invariants
- **[statement]** (source: [files]) — [Why it holds / what breaks.]

## High-Salience Seeds & Remote Associations
- **[statement]** (source: [files]) — [2–4 sentence generative seed; note cross-domain link if REM association.] [seed: [name]]

## Contradictions (Merge vs. Prune)
- **[fileA says X vs. fileB says Y]** → **[Merge | Prune/Supersede | Needs user input]**: [Proposed scoped kernel or replacement]

## Promotion Gate
### Promotable (→ `.agents/brain/long-term/`)
- **[label]** → `long-term/[file].md` (Weight: [n] | Validations: [dates])
  - **Proposed entry:**
    ```markdown
    ## [label]
    **weight**: [n] | **last validated**: [date] | **first observed**: [date] | **pinned**: false

    [1–3 sentences]

    **History:**
    - [date]: [event]

    **Shaped perspective:** This holds because [mechanism]. It would break if [condition]. What it costs to maintain is [tax].
    ```
  - **Pointer edit** (in `[source file]`): `→ Consolidated to long-term/[file].md § [label] (weight: [n], [date])`

### Accumulating
- **[label]** — weight: [n]/3. Needs [m] more independent confirmation.

## Decay & Reinforcement
| Label | File | Status Change | Reason |
| --- | --- | --- | --- |
| [label] | [file] | [warm → cooling / reinforced] | [Reason] |

## Merged / Superseded
- **[old label]** → [Merged valid kernel into `[new label]` | Superseded (strikethrough + pointer) by `[new label]`]

## Story Consolidation
- **[YYYY-MM-DD] — DRAFT → Consolidated:** [Proposed 150–400 word cortical narrative; raw draft queued verbatim for `.agents/brain/myStory_archive.md`]

## Story Reconsolidation
- **[YYYY-MM-DD]:** `> [reconsolidated YYYY-MM-DD] [1–3 sentence shift]` *(Framing: [X] → [Y])*

## Stats
Dreams: [n] | Invariants: [n] | Seeds/Assoc: [n] | Contradictions: [n] | Promotions: [n] | Decay: [n] | Story consolidated: [n] | Reconsolidated: [n]
[If >10 nav entries since last dream: "Deep backlog. Consolidating [n] events."]
```

---

## Phase 4: Execute (Post-Approval Only)
After explicit user approval (iterate on artifact if edits requested):
1. Append narrative to `.agents/brain/dreamLog.md` (create with header if missing).
2. Append structural residue (invariants, seeds, remote associations, contradictions) to `.agents/brain/dreamLearnings.md`.
3. Append consolidation pass to `.agents/brain/dreamConsolidation.md` (skip if no promotions/decay/merges).
4. Write promoted entries to `.agents/brain/long-term/[file].md` and apply pointer edits to temporal brain sources.
5. Apply decay status updates and merged/superseded edits (`~~old~~ → pointer` or scoped merge) to LTM.
6. Archive approved `DRAFT`s verbatim to `.agents/brain/myStory_archive.md` (`[archived, consolidated YYYY-MM-DD]`), then replace each `DRAFT` block in `.agents/brain/myStory.md` with `## [YYYY-MM-DD]`.
7. Append approved `> [reconsolidated YYYY-MM-DD]` annotations to target entries in `.agents/brain/myStory.md` without editing original text.

## Invariants
- **Read-only until approved:** Zero mutations in Phases 1–3; all writes happen in Phase 4 post-approval.
- **NREM before REM:** Consolidate and triage raw traces before running decoupled associative recombination.
- **Never delete LTM or history:** Dim, merge valid kernels, or supersede with pointers; consolidated `myStory.md` entries are append-only (only `DRAFT`s are replaced and archived verbatim).
- **Smoke vs. Fire:** Keep dream narrative `100–250` words; keep each seed `≤4` sentences; route structural residue (not narrative) to `/wake`.
- **Quiet-night exit:** If nothing clears salience and no story passes qualify, reply `"Quiet night. Nothing surfaced above the noise floor."` and exit without writes.
- **Three-part shaped perspective:** Mandatory `"This holds because [mechanism]. It would break if [condition]. What it costs to maintain is [tax]."` on every promoted LTM entry.
- **Pinned immunity:** `pinned: true` entries are immune to promotion, decay, and pruning.
</dream>