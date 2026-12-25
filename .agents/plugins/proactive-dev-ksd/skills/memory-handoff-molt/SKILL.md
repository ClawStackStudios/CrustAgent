---
name: memory-handoff-molt
description: >-
  Manages the 4-Pillar Cognitive Memory Equilibrium (/story -> /dream -> /wake -> /forget),
  cold-bootable session handoffs, Docs-Bow-to-Code 4-zone audits, and self-cleaning stage
  molting. Use when closing a session, consolidating memory, handing off across sessions,
  or reconciling docs.
---

# 4-Pillar Cognitive Memory, Cold Handoffs & Molting

## 1. The 4-Pillar Cognitive Memory Equilibrium
Memory is separated into four distinct cognitive registers bundled inside this plugin, governed by the 12-file **Invariable Brain Contract** in [`references/BRAIN_SOP.md`](./references/BRAIN_SOP.md) (scaffold deterministically in any repo via `python3 ../../scripts/brain_init.py --workspace <repo>`):
- **Skills:** [`story`](../story/SKILL.md), [`dreaming`](../dreaming/SKILL.md), [`waking-up`](../waking-up/SKILL.md), [`forgetting`](../forgetting/SKILL.md), [`memory`](../memory/SKILL.md), and [`long-term-memory`](../long-term-memory/SKILL.md).
- **Isolated Sub-Agents:** [`dreamer`](../../agents/dreamer/agent.md) (`read-only`) and [`forgetter`](../../agents/forgetter/agent.md) (`read-write`, runs on a bespoke brain branch). If either sub-agent is not already registered in `<subagents>` in a fresh workspace, register it on-the-fly via `define_subagent` (`EnableWriteTools: false` for `dreamer`; `EnableWriteTools: true` for `forgetter`) using its bundled `agent.md` prompt so the plugin remains 100% self-contained.

1. **`/story` — Self (Waking Encoding, Conway's SMS):**
   - **Strict Source Monitoring:** `"I"` is *strictly* the agent. Separate external user triggers (`[user]`) from self-generated cognitive operations (`I` deliberated/chose/erred).
   - **Causal Segmentation (3–7 beats) + Salience (1–3) + Tag-and-Capture:** Flag `Violates` and `Novel` script edges; `salience 3` turning points rescue adjacent setup/aftermath beats.
   - **Hippocampal `DRAFT`s + Decisions:** Write `## [YYYY-MM-DD] — DRAFT` in `myStory.md` and `salience >= 2` choices (with `Source`, `Felt reason`, `Valence`, `Confidence`) in `decisionsMade.md` (post-approval).
   - **Conditional Negative Lessons:** Record failed paths as *"Looks like X, do not change to Y because Z holds (verified by ...)"* to prevent both zombie bugs and superstition.
2. **`/dream` — Knowledge (Offline NREM → REM via `dreamer` sub-agent):**
   - **Order is load-bearing:** NREM runs faithful replay, competitive down-selection (`hot` / `cooling` 30–90d / `cold` >90d), ACC conflict tagging, `>=3`-validation promotion gate, and `DRAFT` → cortical transfer (`myStory_archive.md` verbatim archive) *first*. REM runs decoupled *only* on consolidated schemas + LTM for remote association, emotional depotentiation, Merge-or-Prune, and prediction-error-gated reconsolidation (`> [reconsolidated YYYY-MM-DD]`).
   - **Smoke vs. Fire:** Associative narrative (`dreamLog.md`) is *smoke*; structural residue (`dreamLearnings.md` + 3-part shaped perspective *"This holds because [mechanism]. It would break if [condition]. What it costs to maintain is [tax]."*) is *fire*.
3. **`/wake` — Context (Morning Re-Entry & Prospective Priming):**
   - Triage unwoven `dreamLearnings.md` via the Inverted-U curve (`Assimilate` | `Accommodate` | `Parallel` | `Discard`).
   - **Conflict Arbitration:** `pinned: true` blocks edits; single uncorroborated insight vs. entrenched LTM parks in limbo (`woven: parked | awaiting: [evidence]`).
   - Write **Prospective Priming** (salience shift, primed frame, habit shift) into `activeContext.md`.
4. **`/forget` — Capacity (Blind `Latent → Silent` Engrams via autonomous `forgetter` sub-agent):**
   - **Silent, Never Destroyed:** On a clean worktree + bespoke branch, `forgetter` executes directly in isolation — silencing promoted/superseded/stale (`>30d`)/redundant temporal entries from `activeContext.md` AND aged consolidated chapters from `myStory.md` (`>30d` old and outside the 5 most recent consolidated chapters; never `DRAFT`s; correspondence-gated, never coherence-pruned) into 1-sentence git-anchored seeds in `.agents/brain/dissolved.md`.
   - **Zero Content Leak to Parent:** `forgetter` commits directly on the bespoke branch and returns **only** an opaque count receipt + `git show <hash>` so the waking parent never sees what was forgotten.
   - **Immunity:** Never dissolve `<7d` entries, `pinned: true`, latest entry in `activeContext.md`, `DRAFT`s or the 5 most recent consolidated chapters in `myStory.md`, `woven: parked`, or `myStory_archive.md`, `decisionsMade.md`, `dream*.md`, `long-term/`, `dissolved.md`.
   - **Asymmetric Cue Recovery:** Never auto-load `dissolved.md`. Un-silencing via `git show` is transient by default; if brought back, re-integrate via `/wake` as a subordinate cross-reference so current context keeps priority.

## 2. Cold-Boot Multi-Session Handoff Protocol
Produce a self-contained handoff artifact with 5 mandatory blocks so a fresh session boots with zero amnesia:
1. **Verified Repo Baselines Table:** Repo, absolute path, branch, exact `HEAD` commit hash, open issues/milestones.
2. **Deep Reference Pointers:** Exact paths to anchor specs/blueprints to read *before* coding.
3. **Non-Negotiable Shared Contracts:** Locked 1:1 wire/schema interfaces, LOC/security invariants, and untracked files never to stage.
4. **Ordered Execution Trail + Technical Traps:** Dependency-ordered steps calling out platform/DB/UI traps explicitly.
5. **Ready-to-Paste Boot Prompt:** Exact reading order, PR/branch mechanics, and starting task.

## 3. Docs-Bow-to-Code (4-Zone `/walk-the-docs`) & Self-Cleaning Molt
- **Zone 1 (Root Manifests):** `package.json`/`Cargo.toml`, `README.md`, `SECURITY.md`, `ARCHITECTURE.md`, `CHANGELOG.md`, single active `RELEASE-vX.Y.Z.md`.
- **Zone 2 (Docs Portal):** Cross-check routes, DB schemas, constants, and health payloads directly against runtime source.
- **Zone 3 (Domain Specs):** Sync `.agents/skills/project/specs/` contracts.
- **Zone 4 (Roadmap & Hygiene):** Keep latest 3 releases in `ROADMAP.md`, purge resolved `TODO` markers, and run `python3 ../../scripts/ksd_audit.py --workspace <repo> --strict`.
- **Self-Cleaning Stage Molt:** After Stage XX passes Dual-Testing and merges to `main`, delete **ONLY** `stages/stage-XX/` (`git rm -r`) and slide the active stage pointer forward; Git history preserves the pruned slice permanently.
