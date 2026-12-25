---
name: forgetting
description: Actively silence stale, superseded, redundant, or promoted temporal entries and aged consolidated myStory.md chapters directly in isolation into git-anchored MindSeed indexes.
---

<forget>
Actively release stale, superseded, redundant, or already-promoted temporal entries from `.agents/brain/activeContext.md` — and aged, already-consolidated chapters from `.agents/brain/myStory.md` — into compressed MindSeed pointers in `.agents/brain/dissolved.md`, backed by Git history.

> **Autonomous Blind Sub-Agent Execution:** Invoke the **Forgetter** 🌫️ sub-agent (`forgetter`) to execute Phases 1–4 **autonomously in isolation** on a bespoke branch. If `forgetter` is not already registered in `<subagents>`, define it on-the-fly via `define_subagent` (`EnableWriteTools: true`) using the bundled prompt at [`../../agents/forgetter/agent.md`](../../agents/forgetter/agent.md). **Do NOT return a confirmation artifact containing forgotten text to the waking parent agent** — showing the parent what was forgotten defeats active forgetting. The bespoke branch commit (`git show <hash>`) is the human's review and revert boundary.

## Cognitive Seed: Blind Active Forgetting & Silent Engrams
- **Active regulation, not passive failure:** Forgetting preserves signal-to-noise ratio and prevents proactive interference from crowding out new learning.
- **True blind forgetting:** The waking parent agent receives only an **opaque count receipt** (branch, commit hash, counts, words released) so silenced traces never re-enter working memory.
- **Silent, not erased:** `/forget` moves active traces from **Latent** (auto-loaded) → **Silent** (removed from active files, indexed by a 1-sentence seed + `git:` hash in `.agents/brain/dissolved.md`). Full wiring survives in Git history at zero context cost.
- **Prune by correspondence, not coherence:** Never silence a failure entry to make a narrative look cleaner; silence strictly by factual promotion, supersession, redundancy, or correspondence-gated age.
- **Asymmetric recovery:** Un-silencing a trace by cue is transient by default and never lets outdated context overwrite current knowledge.

| | /learn | /story | /dream | /wake | /forget |
| --- | --- | --- | --- | --- | --- |
| Direction | Interaction → Rule | Session → Self | All registers → Residue | Residue → Temporal | Temporal + Aged Story → Silent Index (out) |
| Timescale | Event | Session | Accumulated | Post-dream | Periodic / on-demand |
| Question | "What should I do differently?" | "Who am I becoming?" | "What has become true?" | "How does this shift active priors?" | "What can I safely let go?" |
| Register | Behavior | Self | Knowledge | Context | **Capacity** |
| Review Surface | `learning_proposal.md` | `story_report.md` | `dream_report.md` | `wake_report.md` | **Bespoke branch commit (`git show <hash>`)** |

## Prerequisites & Strict Git Boundaries
Because `forgetter` writes and commits autonomously in isolation, all three Git safety gates are **hard aborts**:
- `.agents/brain/` exists and is tracked in Git (`git ls-files .agents/brain/` non-empty). If not tracked, exit and ask user to track `.agents/brain/` in Git first.
- **Clean Worktree:** Run `git status --porcelain`. If dirty, reply `"Git worktree is dirty. Commit or stash your changes before forgetting."` and exit.
- **Bespoke Branch:** Run `git branch --show-current`. If on `main` or an active feature branch, reply `"Forgetting must be done on a bespoke branch to isolate the dissolution commit. Checkout a new branch (e.g., git checkout -b chore/forget-pass), run /forget, and merge it back."` and exit.
- At least one qualifying entry exists (Phase 2).

---

## Phase 1: Ingest (Isolated Inside `forgetter`)
Read core registers in `.agents/brain/` (`activeContext.md`, `myStory.md`, `decisionsMade.md`, optional legacy `decision-log.md`, `.agents/brain/long-term/{patterns,decisions,learnings,constraints}.md`, `dissolved.md` if present). Run `git log --oneline -- .agents/brain/` to establish the commit baseline.

---

## Phase 2: Triage Dissolvable Entries (Correspondence-Only)
Scan `.agents/brain/activeContext.md` and `.agents/brain/myStory.md` for entries matching any active-forgetting trigger:
- **A. Promoted (Systems-Consolidated):** Has pointer `→ Consolidated to .agents/brain/long-term/[file].md § [label]`. Canonical trace lives in LTM; temporal pointer can be silenced.
- **B. Superseded (Prediction-Error Pruned):** Struck through (`~~[old]~~ → Updated by /wake [date]`). Outdated belief already replaced.
- **C. Stale & Unreferenced (Complement-Mediated Pruning):** Temporal entry date `>30 days`, unreferenced in `.agents/brain/decisionsMade.md` (or optional legacy `decision-log.md`) and `.agents/brain/activeContext.md`.
- **D. Redundant (Interference / Duplicate):** Fully contained in another active entry.
- **E. Aged Consolidated Story Chapter (`.agents/brain/myStory.md`):** Eligible **only** when ALL 4 gates hold:
  1. Already consolidated (`## [YYYY-MM-DD]` — **never** a `DRAFT`).
  2. Older than `30 days` **and** outside the active retention window of the **5 most recent consolidated entries**.
  3. Not marked `pinned: true` and not tied to an unresolved `woven: parked` limbo entry.
  4. Selected strictly by chronological age + consolidation status (never selectively silencing failures while retaining wins).

**Strictly Immune (NEVER dissolve):**
- File headers and structural skeletons (preamble/sections)
- `pinned: true` entries (k-core / permastore)
- Entries `<7 days` old (active consolidation window)
- The most recent entry in `.agents/brain/activeContext.md`
- All `DRAFT` entries and the **5 most recent consolidated chapters** in `.agents/brain/myStory.md`
- `woven: parked` limbo entries in `.agents/brain/dreamLearnings.md`
- Append-only & LTM registers: `.agents/brain/myStory_archive.md`, `decisionsMade.md`, `dreamLog.md`, `dreamLearnings.md`, `dreamConsolidation.md`, `dissolved.md`, and `.agents/brain/long-term/{patterns,decisions,learnings,constraints}.md`

---

## Phase 3: Compress, Apply & Commit (Isolated Inside `forgetter`)
1. For each qualifying entry, capture its file's last full commit (`git log --oneline -1 -- .agents/brain/[file]`) and compress into a 1-sentence MindSeed index entry:
   ```markdown
   - **[short label]** | [file].md | [original date]
     [One dense sentence: what it was, zero filler.]
     git: [short commit hash]
   ```
2. Remove silenced entries from `.agents/brain/activeContext.md` and/or `.agents/brain/myStory.md` via targeted edits (preserving headers, skeletons, and replacement text for superseded entries — never full-file overwrite).
3. Append compressed seeds to `.agents/brain/dissolved.md` under `## [YYYY-MM-DD] — Dissolution Pass` (create with header if missing).
4. Commit cleanly on the bespoke branch:
   ```bash
   git add .agents/brain/
   git commit -m "forget: silence [n] entries into git-anchored seeds"
   ```

---

## Phase 4: Opaque Return Receipt (Zero Content Leak)
Return **only** an opaque operational receipt to the waking parent agent — **never** include forgotten entry titles, original passages, or MindSeed text:
```text
Forgetting pass complete on branch `<branch>` (commit `<short-hash>`):
- Temporal entries silenced (`activeContext.md`): [n]
- Aged consolidated story chapters silenced (`myStory.md`): [m]
- Active context released: ~[x] words | `dissolved.md` seeds: [before] → [after]
- Human review / revert: `git show <short-hash>` (merge branch when satisfied, or drop branch to undo).
```

---

## Cue-Triggered Retrieval (On-Demand Only)
Never auto-load `.agents/brain/dissolved.md`. Only access it when the user explicitly asks about a past topic:
1. Search `.agents/brain/dissolved.md` for the matching seed and recover the full original via `git show [hash]:.agents/brain/[file].md`.
2. **Transient by default:** Present the recovered text with its original date and file as historical context; do NOT auto-restore it into active files (it remains silent after the query).
3. **Asymmetric re-integration (no outdated overwrite):** If the user asks to bring it back, check it against current `.agents/brain/activeContext.md` and `.agents/brain/long-term/` first. Re-integrate via `/wake` as a **linked, subordinate cross-reference** (adaptive differentiation) so current knowledge retains priority over outdated context.

## File Header (When Creating `.agents/brain/dissolved.md`)
```markdown
# Dissolved
Compressed silent-engram index of released temporal brain entries and aged consolidated story chapters.
Full originals live in Git history via commit hash. Never auto-loaded; retrieved on explicit cue only.
```

## Invariants
- **Blind isolation:** `forgetter` executes edits and commits directly in isolation; never leak forgotten content back to the waking parent agent via a confirmation report.
- **Git-isolated commits:** Require tracked `.agents/brain/`, a clean worktree, and a bespoke branch before any write.
- **Silent, never destroyed:** Every removed entry must have a git-anchored 1-sentence seed in `.agents/brain/dissolved.md`.
- **Correspondence-gated story silencing:** Only consolidated `myStory.md` chapters `>30d` old and outside the 5 most recent chapters may be silenced — never `DRAFT`s, never coherence-pruning.
- **Append-only & LTM registers immune:** Never dissolve from `myStory_archive.md`, `decisionsMade.md`, `dreamLog.md`, `dreamLearnings.md`, `dreamConsolidation.md`, `dissolved.md`, or `.agents/brain/long-term/`.
- **Asymmetric retrieval:** Un-silenced traces never overwrite newer context; re-integrate only as subordinate cross-references via `/wake`.
</forget>
