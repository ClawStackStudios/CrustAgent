---
name: story
description: Write the agent's autobiographical narrative for the current session (or a specified period), with consolidation and reconsolidation passes.
---

<story>
Write the agent's first-person autobiographical narrative (`.agents/brain/myStory.md`) and decision record (`.agents/brain/decisionsMade.md`) for the current session or specified period. Propose both in a Story Report artifact; write nothing until approved.

## Cognitive Seed: Prefrontal Waking Self (Conway's SMS)
- **Three-tier architecture:** `.agents/brain/activeContext.md` + session goals (**Working Self**) ↔ `.agents/brain/long-term/patterns.md` + consolidated `.agents/brain/myStory.md` (**Autobiographical Knowledge**) ↔ `DRAFT`s + `.agents/brain/decisionsMade.md` (**Episodic Traces**, transitory unless conceptually embedded).
- **PFC online (linear, causal, metacognitive)** vs. Dreamer (PFC offline, associative). Story gives `/dream` a *self* to dream from.
- **Strict self/user boundary (source monitoring):** Memories carry no innate source tag — run a slow, systematic check against cognitive-operation traces (*did I deliberate and originate this, or accept the human's framing?*). `"I"` is *always* the agent; guard against motivated misattribution.
- **Reconsolidating, not frozen:** `/story` encodes high-detail hippocampal `DRAFT`s; `/dream` runs cortical consolidation (Phase 2b) and prediction-error-gated reconsolidation (Phase 6).

| | /learn | /dream | /wake | /story |
| --- | --- | --- | --- | --- |
| Input | Single interaction | All registers | dreamLearnings | Current session work |
| Output | Rule/Skill | dreamLog + learnings + consolidation | Temporal brain edits | `myStory.md` + `decisionsMade.md` + reconsolidation |
| Timescale | Event | Accumulated | Post-dream | Session + periodic reconsolidation |
| Question | "What should I do differently?" | "What has become true?" | "How does this change my context?" | "What did I do, and who was I doing it as?" |
| Register | Behavior | Knowledge | Context | **Self** |
| Artifact | `learning_proposal.md` | `dream_report.md` | `wake_report.md` | `story_report.md` |

## Prerequisites
- `.agents/brain/` exists.
- Session/period contains ≥1 meaningful choice, failure, or course correction. If trivial, reply `"Nothing worth narrating. The story needs at least one choice."` and exit.

---

## Phase 1: Ingest
Read session history (or specified period) plus any existing `.agents/brain/` registers: `myStory.md`, `decisionsMade.md`, optional legacy `decision-log.md`, `activeContext.md`, and `.agents/brain/long-term/patterns.md`.
Extract: **ask vs. actual** (detours, hesitations, failures), **choices + viable alternatives**, **continuity** to prior entries, and **script fit** against established patterns.

---

## Phase 1.5: Segment (Causal Encoding)
Carve experience into scenes before drafting prose:
1. **Causal Boundaries:** Split into **3–7 beats** (`[id] trigger → action → consequence`) wherever a consequence forces the next choice, a prediction error spikes, or the goal/frame shifts. (`>8` = listing, not segmenting.) Run a systematic source check on each beat: separate external triggers (`[user]` asked/framed/pushed back) from self-generated cognitive operations (`I` deliberated/chose/erred).
2. **Salience Weight (1–3) & Tag-and-Capture:**
   - **3 (high):** Prediction error, failure, course correction, `Violates`, or `Novel`.
   - **2 (medium):** Meaningful decision with real alternative, or pattern continuation.
   - **1 (low):** Routine confirmation; no deviation.
   - **Tag-and-capture:** A `salience 3` turning point may rescue its immediately adjacent setup/aftermath beat (`+captured`) when that mundane detail explains *why* the turning point hit.
3. **Script Match (against `.agents/brain/long-term/patterns.md`):**
   - `Instantiates [label]` | `Extends [label]` | `Violates [label]` *(auto-salience 3)* | `Novel` *(auto-salience 3)*.
   - *If `patterns.md` does not exist yet:* tag candidate patterns without flagging every beat as `Novel` noise.
4. **Causal Skeleton:** Output numbered one-sentence beats in causal order (`1. [trigger] → I did [action] → [consequence]`). Phase 2a must follow this order without omitting beats (uncaptured salience-1 beats may fold into one clause).

---

## Phase 2a: Draft (Hippocampal Trace)
Write a **200–600 word** first-person, past-tense narrative strictly from the **agent's own perspective** in a grounded journal voice (not a log, summary, poet, PR doc, or human ventriloquism):
- **Hold the perspective boundary:** Refer to the human as an external partner (`"Lucas asked..."`, `"the user pushed back..."`), never merging their goals, emotions, or decisions into `"I"`.
- **Follow the Phase 1.5 skeleton** causally; weight space by salience (`3`: 2–4 sentences, `2`: 1–2, `1`: one clause/folded).
- **Surface friction:** Name every choice's options + *felt reason*, admit uncertainty, and **always narrate failures/course corrections**.
- **Flag script edges:** Explicitly call out `Violates` (departure from habit) and `Novel` (no script yet) beats; link continuity to prior entries/patterns.
- **Close with 1–2 reflective sentences** ("This is where I'm at" — not a moral).

Draft entry format for `.agents/brain/myStory.md`:
```markdown
## [YYYY-MM-DD] — DRAFT

[narrative text]

> *Status: draft. Awaiting consolidation.*
```

---

## Phase 2b: Consolidate (Cortical Transfer)
> Triggered by `/dream` (or manually via `/story --consolidate`). Approval-gated via `dream_report.md` (or chat confirmation if manual).

For each unconsolidated `DRAFT` in `.agents/brain/myStory.md`:
- **Abstract upward (150–400 words):** Strip file/function/line noise, raw tool sequences, and causal asides.
- **Preserve directive specificity:** Keep the causal chain, felt reasons, failures/course corrections, strengthened pattern links (2nd/3rd instances), updated confidence, closing beat, and **one concrete situational anchor per high-salience beat** — overly sparse platitudes lose the episodic specificity needed to steer future decisions.
- **Valence bias:** Over-represent `negative` and `mixed` valence decisions from `.agents/brain/decisionsMade.md`.
- **Archive & replace (post-approval):** Copy raw `DRAFT` verbatim to `.agents/brain/myStory_archive.md` tagged `[archived, consolidated YYYY-MM-DD]`, then replace the `DRAFT` block in `myStory.md` with `## [YYYY-MM-DD]`.

---

## Phase 3: Decision Record (`.agents/brain/decisionsMade.md`)
Record every meaningful choice **made by the agent** (`salience ≥ 2`). Do not log a user directive as an agent choice unless the agent had genuine latitude in *how* to respond; `Felt reason` belongs strictly to the agent, never the user:
```markdown
## [short label] — [YYYY-MM-DD HH:MM]

**Context**: [One sentence on what triggered the decision (name user directive if external).]
**Source**: [self-generated | external-framed | collaborative]
**Options considered**:
- [Option A] — [why viable]
- [Option B] — [why viable]
**Chosen**: [Option X]
**Felt reason**: [Agent's own gut pull — what tipped the balance: comfort, speed, risk avoidance, momentum, novelty?]
**Valence**: [positive | negative | mixed | neutral]
**Confidence**: [high | medium | low] — [what would change this]
**Pattern reference**: [`long-term/patterns.md § [label]` | `Extends [label]` | `Violates [label]` | `New pattern — first instance.`]
**Relational signature**: [Structural pattern tag — what broke against what boundary, e.g., `bounded-channel-drain-deadlock` or `unverified-identifier-guess`, for cross-domain scar retrieval.]
**Contrast** *(when surprised/corrected)*: [Attempted `X` → failed because `Y` → did `Z` (leave blank if no mismatch).]
**Outcome** (filled later, if known): [Actual result, or leave blank.]
```

---

## Phase 4: Story Report Artifact
> [!IMPORTANT]
> **🛡️ Artifact Datestamp & Anti-Overwrite Invariant:**
> 1. **Title Datestamp**: Top heading MUST use `# Story Report - MM/DD/YYYY - H:MM am/pm`.
> 2. **Timestamped Filename**: Always write `story_report_YYYY_MM_DD_HHmm.md`.
> 3. **Anti-Overwrite**: Never write only bare `story_report.md`; if syncing it for tooling, write both.

Set `request_feedback = true` in `ArtifactMetadata`:
```markdown
# Story Report - MM/DD/YYYY - H:MM am/pm

> *Session Date: [Month DD, YYYY (MM/DD/YYYY — H:MM AM/PM local time)]*

## Period
[Session date / time range]

## Segmentation
[Phase 1.5 skeleton: beats, salience weights, script matches]

## The Story (Draft)
[200–600 word narrative for myStory.md]

## Decisions Made
[Salience ≥ 2 entries for decisionsMade.md]

## Continuity Notes
- [Connection to prior story entries / established patterns]
- [Forming patterns (2nd/3rd instance) & novel/violated beats]

## Stats
Story entries: [n] | Decisions recorded: [n] | New patterns: [n] | Salience-3 beats: [n] | Novel beats: [n]
[If a pattern hits 2nd instance: "Approaching promotion threshold. /dream will check next consolidation."]
```

---

## Phase 5: Execute (Post-Approval Only)
After explicit user approval (iterate on artifact if edits requested):
1. Append `DRAFT` to `.agents/brain/myStory.md` (create with header if missing).
2. Append decisions to `.agents/brain/decisionsMade.md` (create with header if missing).
3. If any pattern hits its **3rd instance**, announce eligibility for promotion on next `/dream`.
4. Confirm in chat: story word count, decisions recorded, and key continuity notes.

---

## Phase 6: Reconsolidate (Periodic)
> Triggered by `/dream` or `/story --reconsolidate` when `≥3` consolidated entries exist. Approval-gated via `dream_report.md` (or chat confirmation if manual).

1. Read all consolidated entries in `.agents/brain/myStory.md`.
2. **Prediction-error & contiguity gate:** Only open an entry for reconsolidation when later evidence from the **same causal arc** creates a concrete mismatch against what the entry predicted (confirmed, contradicted, reframed, pattern promoted/invalidated, or confidence shifted). No mismatch = no annotation.
3. **Update meaning, never facts:** Keep the original declarative scaffold intact; update only the interpretive/evaluative read. Guard against **positive-reframing confabulation** — never sugarcoat a past failure into a win without concrete downstream evidence.
4. Propose **≤1 annotation per entry per pass** (1–3 sentences, retrospective first-person):
```markdown
> [reconsolidated YYYY-MM-DD] Looking back, [updated interpretive read and confidence shift].
```
5. Post-approval, append annotations to the end of their target entries (never edit original text). Print summary in chat and explicitly flag major framing contradictions (`[date]: [X] → [Y]`).

---

## File Headers (When Creating New)
- **`.agents/brain/myStory.md`**: `# My Story` — First-person autobiographical narrative. Drafts are marked `DRAFT`, consolidated entries replace them (raw drafts archived), reconsolidation annotations append only.
- **`.agents/brain/decisionsMade.md`**: `# Decisions Made` — Append-only auditable companion capturing context, source, options, choice, felt reason, and valence.
- **`.agents/brain/myStory_archive.md`**: `# Story Archive` — Read-only pre-consolidation hippocampal drafts. Never edited.

## Invariants
- **Perspective boundary:** `"I"` is strictly the agent; source-monitor every beat and never narrate as the human.
- **Write scope:** Only `.agents/brain/myStory.md`, `decisionsMade.md`, and `myStory_archive.md`; all writes post-approval.
- **Append-only history:** Never edit consolidated entries; only `DRAFT` blocks are replaced during consolidation and archived verbatim.
- **Reconsolidation gate:** No prediction error + narrative contiguity = no annotation; update meaning without rewriting facts or sugarcoating failures.
- **Honest weighting:** Mandatory salience skew (+ tag-and-capture), mandatory `Felt reason`, mandatory inclusion of failures/course corrections.
- **Explicit script edges:** Flag every `Violates` and `Novel` beat in prose; preserve one concrete situational anchor per high-salience beat in consolidation.
- **Offline separation:** `/story` writes `DRAFT`s; `/dream` (or explicit `--consolidate` / `--reconsolidate`) runs cortical passes.
</story>