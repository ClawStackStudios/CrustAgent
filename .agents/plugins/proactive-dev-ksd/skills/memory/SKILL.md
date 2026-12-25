---
name: memory
description: Manage short-term working memory (.agents/brain/activeContext.md and temporal state) — focus-of-attention chunking, active eviction, and 3-stage encoding triage toward /story and /dream.
---

<memory>
Sync the temporal working-memory baseline (`.agents/brain/activeContext.md`) with the live state of the session. Propose edits in a Memory Report artifact; write nothing until approved.

## Cognitive Seed: Working Memory & the Front Door
- **Embedded-processes focus (~3–4 integrated chunks, Cowan 2001):** Working memory is not a giant separate buffer; it is a capacity-limited **focus of attention** inside *activated LTM* (~15–30 s without maintenance). Treat `activeContext.md` as that live focus, not a growing log.
- **Chunking = LTM pointer compression (Baddeley's episodic buffer):** A slot holds a **schema pointer** (`→ long-term/patterns.md § [label]`, `<12-word` operational seeds), not a raw copy of features already stored in LTM. Expertise compresses more meaning per slot rather than enlarging the buffer.
- **Sparse bursts + activity-silent holding (Stokes 2015 / Lundqvist et al. 2018):** Active manipulation uses brief bursts; passive holding stays silent in synaptic state (files, receipts, registers) until reignited on demand.
- **Active eviction, not passive drift (Oberauer / Ecker):** Updating switches from *maintenance mode* to *updating mode* — actively removing finished or superseded items *before* encoding replacements to prevent **proactive interference** between similar tasks.
- **Perspective boundary:** `"I"` is strictly the agent; attribute user directives and preferences separately.

## Role Split (Zero Overlap)
| Skill | Memory System | Owns |
| --- | --- | --- |
| **`/memory`** *(this)* | Working / Short-Term | `activeContext.md` + temporal state deltas, eviction, encoding triage |
| `/story` | Episodic / Self | `myStory.md` (`DRAFT`s) + `decisionsMade.md` |
| `/dream` | Offline Consolidation | NREM → REM, `DRAFT` → cortical, **only owner of `long-term/` promotions/decay** |
| `/wake` | Neocortical Integration | Weaving `dreamLearnings.md` residue & prospective priming |
| `/forget` | Active Forgetting | `Latent → Silent` git-anchored seeds in `dissolved.md` |
| `long-term-memory` | Crystallized LTM | Entry schema, spaced invariance, permastore/cooling, anti-dogma rules |

## Prerequisites
- `.agents/brain/` exists (create `activeContext.md` if missing).
- Optional registers read if present: `.agents/brain/decisionsMade.md`, optional legacy `.agents/brain/decision-log.md`, and `.agents/brain/long-term/{patterns,decisions,learnings,constraints}.md`.

---

## Phase 1: Ingest
Read existing `.agents/brain/activeContext.md`, `.agents/brain/long-term/{patterns,decisions,learnings,constraints}.md` (read-only — to avoid duplicating ratified entries), and the current session's verified state changes.

---

## Phase 2: Working-Memory Triage & Eviction
1. **Update Focus (`activeContext.md`):** Keep only the live baseline, **~3–4 active chunks / watchpoints**, pointers to ratified LTM, and `<12-word` operational seeds.
2. **Active Eviction:** Explicitly list finished, stale, or superseded items to remove from active focus (do **not** let dead items linger beside similar active ones).
3. **3-Stage Encoding Gate (Flag for `/story` — Do NOT Write Stories Here):**
   Check whether any session item cleared all three gates (failure at any stage = evaporates with no durable record):
   - **Stage 1 — Phasic ACh Mode Switch *(Hasselmo 1999/2006)*:** Novelty, prediction error, or goal shift flipped the session from *retrieval mode* (reusing existing patterns) to *encoding mode* (writing new feedforward input).
   - **Stage 2 — Early LTP Synaptic Tag *(DG pattern separation)*:** Concrete, distinct event (`[trigger → action → consequence]`) that does not collapse into an existing routine pattern.
   - **Stage 3 — DA/NE PRP Capture *(Frey & Morris 1997 STC)*:** Salience, real cost, or error stabilizes the fleeting tag into durable storage — including **retroactive rescue** (*weak-before-strong*) when a later failure makes an earlier mundane step pivotal.
   - Items clearing all 3 → flag as **`Encode via /story`**. Items failing any gate → let evaporate cleanly once evicted.
4. **Watch for Candidate Patterns (Read-Only):** Count hits across `decisionsMade.md` / `decision-log.md` and note `accumulating (n/3)` or `ready for /dream` — **never promote or mutate `.agents/brain/long-term/` directly**.

---

## Phase 3: Produce Memory Report Artifact
> [!IMPORTANT]
> **🛡️ Artifact Datestamp & Anti-Overwrite Invariant:**
> 1. **Title Datestamp**: Top heading MUST use `# Memory Report - MM/DD/YYYY - H:MM am/pm`.
> 2. **Timestamped Filename**: Always write `memory_report_YYYY_MM_DD_HHmm.md`.
> 3. **Anti-Overwrite**: Never write only bare `memory_report.md`; if syncing it for tooling, write both.

Set `request_feedback = true` in `ArtifactMetadata`:
```markdown
# Memory Report - MM/DD/YYYY - H:MM am/pm

> *Session Date: [Month DD, YYYY (MM/DD/YYYY — H:MM AM/PM local time)]*

## Focus Updates (`.agents/brain/activeContext.md`)
### [file].md
**Action**: [Add | Refine | Supersede | Evict]
**Proposed text:**
```markdown
[Minimal schema pointer or active baseline delta]
```

## Evicted from Active Focus (Interference Guard)
- **[item]** — reason: [completed | superseded by X | silent in source file]

## 3-Stage Encoding Triage (→ `/story`)
- **[event]** — `[ACh: mode shift | E-LTP: delta | DA/NE: salience/cost]` → **Encode via `/story`**
- **[routine item]** — evaporated (no durable record needed).

## Promotion Readiness (Read-Only → `/dream`)
- **[pattern label]** — weight: `[n]/3` *(ready for `/dream` if `≥3`)*

## Stats
Memory syncs: [n] | Active chunks: [n] | Evicted: [n] | Flagged for `/story`: [n] | Ready for `/dream`: [n]
```

---

## Phase 4: Execute (Post-Approval Only)
After explicit user approval (iterate on artifact if edits requested):
1. Apply approved edits and active evictions to `.agents/brain/activeContext.md`.
2. Confirm in chat: active chunk count, evicted items, any events flagged for `/story`, and any patterns ready for `/dream`.

## Invariants
- **Read-only until approved:** Zero file mutations in Phases 1–3; all writes happen in Phase 4 post-approval.
- **No LTM mutations:** `/memory` never writes to `.agents/brain/long-term/`; only `/dream` promotes, cools, or supersedes crystallized entries.
- **Chunk & pointer discipline:** Store schema pointers and `<12-word` seeds — never duplicate full prose from `long-term/`, `myStory.md`, or source files into `activeContext.md`.
- **Active eviction:** Remove finished or superseded items from active focus to prevent proactive interference; archive-worthy history belongs in `/story` or `/forget`, not bloated `activeContext.md`.
- **Perspective boundary:** `"I"` is strictly the agent; attribute user directives separately.
</memory>
