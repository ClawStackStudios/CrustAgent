---
name: forgetting
description: Actively silence stale, superseded, redundant, or already-promoted entries from the active temporal Brain into git-anchored MindSeed indexes.
---

<forget>
Actively release stale, superseded, redundant, or already-promoted content from `.agents/brain/` into compressed MindSeed pointers in `.agents/brain/dissolved.md`, backed by Git history. Propose all dissolutions in a Forget Report artifact; execute zero writes or commits until approved.

> **Sub-Agent Invocation**: Invoke the **Forgetter** 🌫️ sub-agent (`forgetter`) to run Phases 1–4 read-only in isolation and return `forget_report.md`. If `forgetter` is not already registered in `<subagents>`, define it on-the-fly via `define_subagent` (read-only) using the bundled prompt at [`../../agents/forgetter/agent.md`](../../agents/forgetter/agent.md). Otherwise execute Phases 1–4 inline. Phase 5 (writes + git commit) runs **only after explicit user approval**.

## Cognitive Seed: Active Forgetting & Silent Engrams
- **Active regulation, not passive failure:** Forgetting preserves signal-to-noise ratio and prevents proactive interference from crowding out new learning.
- **Silent, not erased:** `/forget` moves active temporal traces from **Latent** (auto-loaded) → **Silent** (removed from active files, indexed by a 1-sentence seed + `git:` hash in `dissolved.md`). Full wiring survives in Git history at zero context cost.
- **Prune by correspondence, not coherence:** Silence only what is promoted, superseded by predictive failure, stale, or redundant—never prune an inconvenient contradiction or scar just to make the story read cleaner.
- **Asymmetric recovery:** Un-silencing a trace by cue is transient by default and never lets outdated context overwrite current knowledge.

| | /learn | /story | /dream | /wake | /forget |
| --- | --- | --- | --- | --- | --- |
| Direction | Interaction → Rule | Session → Self | All registers → Residue | Residue → Temporal | Temporal → Silent Index (out) |
| Timescale | Event | Session | Accumulated | Post-dream | Periodic / on-demand |
| Question | "What should I do differently?" | "Who am I becoming?" | "What has become true?" | "How does this shift active priors?" | "What can I silence?" |
| Register | Behavior | Self | Knowledge | Context | **Capacity** |
| Artifact | `learning_proposal.md` | `story_report.md` | `dream_report.md` | `wake_report.md` | `forget_report.md` |

## Prerequisites & Strict Git Boundaries
- `.agents/brain/` exists and is tracked in Git (`git ls-files .agents/brain/` non-empty). If not tracked, exit and ask user to track `.agents/brain/` in Git first.
- **Clean Worktree:** Run `git status --porcelain`. If dirty, reply `"Git worktree is dirty. Commit or stash your changes before forgetting."` and exit.
- **Bespoke Branch:** Run `git branch --show-current`. If on `main` or an active feature branch, reply `"Forgetting must be done on a bespoke branch to isolate the dissolution commit. Checkout a new branch (e.g., git checkout -b chore/forget-pass), run /forget, and merge it back."` and exit.
- At least one temporal entry qualifies for silencing (Phase 2).

---

## Phase 1: Ingest
Read all existing files in `.agents/brain/` (temporal brain, `decision-log.md`, `long-term/*.md`, `dissolved.md` if present). Run `git log --oneline -- .agents/brain/` to establish the commit baseline.

---

## Phase 2: Triage Dissolvable Entries
Scan temporal brain files for entries matching any active-forgetting trigger:
- **A. Promoted (Systems-Consolidated):** Has pointer `→ Consolidated to long-term/[file].md § [label]`. Canonical trace lives in LTM; temporal pointer can be silenced.
- **B. Superseded (Prediction-Error Pruned):** Struck through (`~~[old]~~ → Updated by /wake [date]`). Outdated belief already replaced.
- **C. Stale & Unreferenced (Complement-Mediated Pruning):** Entry date `>30 days`, unreferenced in `decision-log.md` sliding window and `activeContext.md`.
- **D. Redundant (Interference / Duplicate):** Fully contained in another active entry.

**Immune (NEVER dissolve):**
- File headers and structural skeletons (preamble/sections)
- `pinned: true` entries (k-core / permastore)
- Entries `<7 days` old (still inside active consolidation window)
- The most recent entry in any file
- `woven: parked` limbo entries in `dreamLearnings.md`
- Append-only historical registers: `dreamLog.md`, `dreamLearnings.md`, `dreamConsolidation.md`, `myStory.md`, `decisionsMade.md`, `myStory_archive.md`, and `dissolved.md`

---

## Phase 3: Compress to Silent Seeds
For each dissolvable entry, find its last full commit (`git log --oneline -1 -- .agents/brain/[file]`) and compress into a 1-sentence MindSeed index entry:
```markdown
- **[short label]** | [file].md | [original date]
  [One dense sentence: what it was, zero filler.]
  git: [short commit hash]
```

---

## Phase 4: Produce Forget Report Artifact
> [!IMPORTANT]
> **🛡️ Artifact Datestamp & Anti-Overwrite Invariant:**
> 1. **Title Datestamp**: Top heading MUST use `# Forget Report - MM/DD/YYYY - H:MM am/pm`.
> 2. **Timestamped Filename**: Always write `forget_report_YYYY_MM_DD_HHmm.md`.
> 3. **Anti-Overwrite**: Never write only bare `forget_report.md`; if syncing it for tooling, write both.

Set `request_feedback = true` in `ArtifactMetadata`:
```markdown
# Forget Report - MM/DD/YYYY - H:MM am/pm

> *Session Date: [Month DD, YYYY (MM/DD/YYYY — H:MM AM/PM local time)]*

## Summary
Proposing to silence [n] entries from [m] files (~[x] words released from active context).

## Dissolvable Entries
### [n]. [short label]
**File**: `.agents/brain/[file].md` | **Trigger**: [Promoted | Superseded | Stale | Redundant]
**Original text:**
```markdown
[Full text being silenced]
```
**Silent seed:**
```markdown
- **[label]** | [file].md | [date]
  [One sentence.]
  git: [hash]
```
**Recovery**: `git show [hash]:.agents/brain/[file].md`

## Retained (Immune)
- **[label]** in `[file].md` — reason: [too fresh | pinned | active ref | structural]

## Archive State & Stats
`dissolved.md`: [current] → [after] seeds | Entries silenced: [n] | Words released: [n] | Active bank: [before] → [after] words
```

---

## Phase 5: Execute (Post-Approval Only)
After explicit user approval (iterate on artifact if edits requested):
1. Remove each approved entry from its source file (preserving file headers/skeletons and replacement text for superseded entries).
2. Append compressed seeds to `.agents/brain/dissolved.md` under `## [YYYY-MM-DD] — Dissolution Pass` (create with header if missing).
3. Commit cleanly on the bespoke branch:
   ```bash
   git add .agents/brain/
   git commit -m "forget: silence [n] entries into git-anchored seeds"
   ```
4. Confirm in chat: entries silenced, files touched, new active bank size, and commit hash.

---

## Cue-Triggered Retrieval (On-Demand Only)
Never auto-load `.agents/brain/dissolved.md`. Only access it when the user explicitly asks about a past topic:
1. Search `.agents/brain/dissolved.md` for the matching seed and recover the full original via `git show [hash]:.agents/brain/[file].md`.
2. **Transient by default:** Present the recovered text with its original date and file as historical context; do NOT auto-restore it into active files (it remains silent after the query).
3. **Asymmetric re-integration (no outdated overwrite):** If the user asks to bring it back, check it against current `activeContext.md` and `long-term/` first. Re-integrate via `/wake` as a **linked, subordinate cross-reference** (adaptive differentiation) so current knowledge retains priority over outdated context.

## File Header (When Creating `.agents/brain/dissolved.md`)
```markdown
# Dissolved
Compressed silent-engram index of released temporal brain entries.
Full originals live in Git history via commit hash. Never auto-loaded; retrieved on explicit cue only.
```

## Invariants
- **Read-only until approved:** Zero file mutations or git commits in Phases 1–4; all execution happens in Phase 5 post-approval.
- **Git-isolated commits:** Require a clean worktree and bespoke branch before silencing.
- **Silent, never destroyed:** Every removed entry must have a git-anchored 1-sentence seed in `dissolved.md`.
- **Append-only registers immune:** Never dissolve from `myStory.md`, `myStory_archive.md`, `decisionsMade.md`, `dreamLog.md`, `dreamLearnings.md`, `dreamConsolidation.md`, or `long-term/`.
- **Asymmetric retrieval:** Un-silenced traces never overwrite newer context; re-integrate only as subordinate cross-references via `/wake`.
</forget>