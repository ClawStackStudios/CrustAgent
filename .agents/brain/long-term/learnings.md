# Long-Term Learnings

> Ratified empirical lessons (weight >= 3). Append-only history; `pinned: true` entries are immune to decay.

## Read the Live Body Before Cutting, Staging, or Claiming
**weight**: 18 | **last validated**: 2026-12-31 | **first observed**: 2026-12-16 | **pinned**: false

Verify actual struct definitions, store unions, plugin specs, concurrent branch updates, and `git status` before drafting edits, staging commits, or citing counts. Never substitute memory or plan summaries for reading the target file body.

**History:**
- 2026-12-16: Reading `plugins.md` revealed Antigravity does not auto-discover `plugins/<name>/agents/`, leading to `define_subagent` fallback.
- 2026-12-17: Owned ambiguous *"unthinking"* wording in self-draft before attributing it to a commenter.
- 2026-12-19: Inspected concurrent update `d7cd0107` before cutting `Turbo` mode, preserving `/distill` locks.
- 2026-12-19: Inspected staged index explicitly to exclude `__pycache__/` and `.agents/scratch/` from `b9fcabd`.
- 2026-12-20: Read `useBrainPanelStore.ts` before wiring `CenterPane.tsx`, catching `setActiveTab('terminal')` vs `setMode('terminal' | 'review')`.
- 2026-12-20: Dropped unverified Brave citations (`Wiltgen` vs. `Chun` misattribution) after crosschecking live `long-term/patterns.md`.
- 2026-12-21: Caught `hooks/user_loader.rs` bypassing `BrainPaths` and `db.rs` already claiming `Migration 006` and `007` by reading live files.
- 2026-12-22: Anchored `memory/SKILL.md` to verified landmark frameworks only and queried GitHub API for exact numeric ID `372530285`.
- 2026-12-23: Reading `pty_cmds.rs` exposed sync `pub fn pty_spawn` Tokio panic; sweeping migration leftovers caught `user_loader.rs:77` and `plugins.rs:134`.
- 2026-12-24: Measuring actual tracked surface (`4` public lines vs. `60` `.agents/` files) prevented an unnecessary clean-room rewrite.
- 2026-12-25: Reading live `compass.rs` and `decisions.rs` before cutting `Gephyros` caught 9 structural gaps (including `f64::NAN`, `Refusal`/`Unknown` collapse, and `DecisionQuestion::Score`).
- 2026-12-26: Loose `edit_file` target in `ProjectTree.tsx` duplicated empty-state JSX until `tsc` caught it; reinforced reading and anchoring surrounding context before editing.
- 2026-12-30: Non-unique `edit_file` target in `policy.rs` mutated `decide_file_read`, ungrep'd `AllowedDirsEditor` prop removal broke two modals, and writing `"Secure and Turbo"` from memory in `00895db` drifted from live `GeneralSettingsTab.tsx`/`policy.rs` until corrected in `c0eeeed`.

**Shaped perspective:** This holds because code, plugin loaders, and concurrent branches drift faster than prose summaries, and direct reads turn speculative fixes into verified strokes. It would break if files are so large or opaque that blind linear reading blows context budgets before targeted slicing (`grep`/outline). What it costs to maintain is one extra read step and the patience to reject fast guesses even under momentum.

## Respect External Build Locks and Calibrate Confidence to Executed Layers
**weight**: 4 | **last validated**: 2026-12-31 | **first observed**: 2026-12-24 | **pinned**: false

Never kill or disrupt a user's running dev server (`tauri dev`) to force Cargo tests through when build locks are held; defer cleanly with an exact follow-up command and align recorded `Confidence` strictly to the highest executed verification layer (`low` if uncompiled/unexecuted, `medium` if build/unit-tested without live UI/runtime observation, `high` only when live-verified).

**History:**
- 2026-12-24: Left Lucas's live `tauri dev` untouched during `Gephyros` Phase 1 and reported `gate::` honestly as unrun until the lock cleared (`39/39` green in Phase 2).
- 2026-12-25: Reflection calibration audit exposed `57/57` (`100%`) `Confidence: high` rubber-stamp bias across unrun UI/runtime slices, establishing the `low`/`medium`/`high` execution-layer rubric.
- 2026-12-26: Deferred `Chat-4`/`Chat-5`/Slice A Rust checks on `exit 124` Cargo lock with `Confidence: low` instead of killing `tauri dev`.
- 2026-12-28: Held `tauri dev` lock deferral until Lucas closed the server, then ran `9/9` unit tests (including deferred `Chat-4`/`Chat-5`) cleanly on first compile.

**Shaped perspective:** This holds because preserving the user's live session and matching confidence to actually executed verification layers prevents both destructive interference and false-green illusions across handoffs. It would break if deferred test commands were omitted from the handoff trail and silently forgotten across sessions. What it costs to maintain is resisting the urge to report "high confidence" on compile-only passes and explicitly queuing the exact command to run once the lock clears.


## Verify Anchors, Callers & Exact Symbols Before Cutting or Pushing
**weight**: 3 | **last validated**: 2026-12-31 | **first observed**: 2026-12-26 | **pinned**: false

Anchor every targeted edit to its unique enclosing block, grep all callers before narrowing any shared component prop/signature, and read exact enum variants and re-export visibility before pushing code to async CI.

**History:**
- 2026-12-26: Loose `edit_file` target in `ProjectTree.tsx` duplicated empty-state JSX until `tsc` caught it.
- 2026-12-30: Non-unique `edit_file` target in `policy.rs` mutated `decide_file_read` (`E0425`), and ungrep'd `onModeChanged` removal from `AllowedDirsEditor` broke `SettingsModal` and `ProjectSettingsModal` (`TS2322`).
- 2026-12-31: Pushing `70fa692` to GitHub CI without reading `gephyros_types.rs` / `gephyros.rs` failed with 4 compile errors (`E0596`, `E0603`, `E0599`); checking callers and exact types first made `#17`, `#3`, and `#4` pass CI on the first push.

**Shaped perspective:** This holds because both targeted patchers and async CI offload amplify silent mismatches between remembered names and live symbol tables into wasted build cycles or wrong-branch edits. It would break if excessive upfront grepping stalled trivial single-line edits where the full file is already open in context. What it costs to maintain is one quick enclosing-context/caller read before editing or pushing.
