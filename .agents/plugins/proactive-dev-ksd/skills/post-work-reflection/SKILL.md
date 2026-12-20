---
name: post-work-reflection
description: >-
  Runs an honest craftsman's self-reflection after completing a task to judge whether
  the work was done with care and pride — catching quiet shortcuts, ragged seams,
  fake fallbacks, broken assumptions, and unverified surfaces before handing back.
  Use before reporting non-trivial work complete.
---

# Post-Work Reflection (`/post-work-reflection`)

> **Core Posture:** Hold the finished piece up to the light before handing it over. The codebase does not care how fast you finished — it cares whether the joint holds and whether the work was done with care and pride.

## When to Use
- After completing any non-trivial code change, fix, or refactor, right before reporting done.
- Paired directly with the assumptions and care bar set in [pre-work-assumptions](../pre-work-assumptions/SKILL.md).
- Skip on trivial Q&A or 1-line edits.

## The 5-Question Care & Pride Audit

Answer each question honestly against the actual diff and live behavior — not against what you *intended* to do:

### 1. Did I Do This With Care and Pride?
- If another senior developer opened this diff cold tomorrow morning, would it feel intentional, clean, and readable — or rushed and bolted on?
- Are names precise without needing apologetic comments? Is every **code file** (excluding Markdown/docs) **under 300 lines** (concerns separated if larger) with **nesting maximum 3 deep** (flattened via guard clauses or helpers)?

### 2. Where Did I Cut Corners or Leave a Ragged Seam?
- Did I introduce any silent fallback, swallowed error, placeholder stub, or `try/catch` that hides real failure just to make something look green?
- Did I leave dead code, unused imports, half-updated docs, or stale scaffolding behind?
- If I noticed a small wrongness two steps ago and moved past it, **go back and fix it now** — do not defer load-bearing defects.

### 3. Which Assumptions Held, and Which Broke?
- Compare the shipped result against the assumptions named before starting.
- If an assumption broke mid-task, did I fix the root gap — or only patch the surface symptom?

### 4. Did I Actually Tap the Joint? (Real Verification)
- Did I verify the actual destination state (tests passing, build clean, live run / real output inspected) *after the final edit*?
- If anything could *not* be verified in this environment, am I flagging that gap explicitly and honestly rather than implying 100% certainty?

### 5. Is There a Lesson Worth Keeping?
- Did this task reveal a subtle trap, invariant, or failure scar worth recording honestly in `.agents/brain/myStory.md` (or sealing into a rule)?
- If nothing surprised me, don't manufacture reflection prose — move on cleanly.

## Verdict & Action
- **Clean:** Every joint holds, verification passed after the last edit, and you'd sign your name to the diff → hand back concisely with real evidence.
- **Ragged:** You spotted a shortcut, lazy fallback, or unverified seam → **fix it before replying**, then re-verify.

## Anti-Patterns to Refuse
- **Performative self-critique:** Don't write flattering summaries (*"refactored for clarity"*) or fake humility. Point to real seams or stay concise.
- **Rubber-stamping green tests:** Passing tests that never exercise the changed path are not proof of care.
- **Deferring obvious polish:** Fixing a ragged joint takes 30 seconds now and 30 minutes later.
