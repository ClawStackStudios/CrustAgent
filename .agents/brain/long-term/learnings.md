# Long-Term Learnings

> Ratified empirical lessons (weight >= 3). Append-only history; `pinned: true` entries are immune to decay.

## Read the Live Body Before Cutting, Staging, or Claiming
**weight**: 7 | **last validated**: 2026-12-21 | **first observed**: 2026-12-16 | **pinned**: false

Verify actual struct definitions, store unions, plugin specs, concurrent branch updates, and `git status` before drafting edits, staging commits, or citing counts. Never substitute memory or plan summaries for reading the target file body.

**History:**
- 2026-12-16: Reading `plugins.md` revealed Antigravity does not auto-discover `plugins/<name>/agents/`, leading to `define_subagent` fallback.
- 2026-12-17: Owned ambiguous *"unthinking"* wording in self-draft before attributing it to a commenter.
- 2026-12-19: Inspected concurrent update `d7cd0107` before cutting `Turbo` mode, preserving `/distill` locks.
- 2026-12-19: Inspected staged index explicitly to exclude `__pycache__/` and `.agents/scratch/` from `b9fcabd`.
- 2026-12-20: Read `useBrainPanelStore.ts` before wiring `CenterPane.tsx`, catching `setActiveTab('terminal')` vs `setMode('terminal' | 'review')`.
- 2026-12-20: Dropped unverified Brave citations (`Wiltgen` vs. `Chun` misattribution) after crosschecking live `long-term/patterns.md`.
- 2026-12-21: Caught `hooks/user_loader.rs` bypassing `BrainPaths` and `db.rs` already claiming `Migration 006` and `007` by reading live files.

**Shaped perspective:** This holds because code, plugin loaders, and concurrent branches drift faster than prose summaries, and direct reads turn speculative fixes into verified strokes. It would break if files are so large or opaque that blind linear reading blows context budgets before targeted slicing (`grep`/outline). What it costs to maintain is one extra read step and the patience to reject fast guesses even under momentum.
