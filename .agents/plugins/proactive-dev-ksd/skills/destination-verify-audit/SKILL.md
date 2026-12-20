---
name: destination-verify-audit
description: >-
  Enforces stacked verification, Destination-State Receipts, the Phase 4.5 Post-Review
  4-Gate Adjacency Sweep, and the 5-Axis Edge-Case Self-Audit. Use before reporting any
  code change complete, merging a PR, or proposing a permanent rule/skill.
---

# Destination-State Verification & 5-Axis Audit

## 1. Stacked Verification Loop (Never Trust a Single Signal)
Execute in order after the **final** edit:
1. **Static & Hygiene Gate:** Typecheck/lint (`tsc --noEmit`, `cargo check`, `ruff`) + run the bundled audit script:
   `python3 ../../scripts/ksd_audit.py --workspace <repo_path>`
2. **Automated Test Suite (100% Pass):** Match the repo's existing test framework and mocks. Fix root causes, never weaken assertions.
3. **Production Build Gate:** Run the actual build command (`vite build`, `cargo build`, etc.).
4. **Live Environment / Destination-State Read-Back:** Watch the live process, inspect persisted DB rows/ciphertext/files, or capture rendered UI screenshots. If physical hardware verification is required, emit a numbered **Live Verification Checklist** for the human partner.

## 2. Destination-State Receipt Protocol (Defeating False-Green Runs)
Never report "Done" from a command exit code or CI green badge alone. Record:
- **Line-by-Line Diff Trace:** Verify `git diff` against the target base branch to confirm migrations, routes, and tests actually landed (catches False-Green PRs where tests ran against un-migrated state).
- **Code-Captured Evidence Receipts:** Prefer `python3 ../../scripts/evidence.py capture --workspace <repo_path> <path:start-end>` over paraphrased claims so receipts carry a verifiable slice hash (staleness-checked via `evidence.py verify`).
- **4-Line Read-Back (for data/batch/migration work):** (1) Source vs. destination count, (2) Explicit failed/skipped IDs, (3) Idempotency/duplicate check, (4) Direct read-back from the destination store.
- **Honest Gap Reporting:** If a runner or device is unavailable, explicitly name the unverified surface rather than implying completion. If the user explicitly asks for an unanchored second opinion, invoke `blind-audit`.

## 3. Phase 4.5 — Post-Review 4-Gate Adjacency Sweep (Before `git merge`)
Mandatory between a `MERGE` review verdict and actual merge:
1. **Gate 1 (Target Base):** Confirm PR targets the intended stage/integration branch, never accidentally `main`.
2. **Gate 2 (Tracker Reconciliation):** Diff changes against the task checklist; promote any omission into an explicit backlog gap.
3. **Gate 3 (4-Question Adjacency Sweep):**
   - What is adjacent to this change?
   - What was unarticulated?
   - Assume everything missed (settings, auth, DB, security, debt) — what broke?
   - Does OWASP or YAGNI override any piece of this?
4. **Gate 4 (Epistemic Doubt Ratification):** Empirically test every `// TODO(uncertainty):` marker against the real runtime before closing.

## 4. The 5-Axis Edge-Case Self-Audit
Run before closing a Craft stroke or proposing a `/learn` rule:

| Axis | Question to Stress-Test |
| :--- | :--- |
| **1. Missing Info** | What unrecorded assumptions, implicit paths, or unverified env states remain? |
| **2. Ambiguous State** | Are there two valid interpretations that could silently diverge? |
| **3. Unusual / Unexpected** | What happens on external workspace edits, branch switches, partial failures, or container quirks? |
| **4. Conflicting Requirements** | Does this clash with existing invariants, `AGENTS.md`, `decisionsMade.md`, or user intent? |
| **5. Out of Scope / Stale** | Did we introduce scope creep, fake fallbacks, or leave zombie scaffolding behind? |

Only **verified outcomes** and **5-Axis audit findings** should be promoted into `.agents/brain/myStory.md` or rules.
