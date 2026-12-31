# Philosophy: Two Minds, One Artifact

> **One artifact, two incomplete minds, a loop that must close on every stroke.**

Most AI coding tools treat the human as a ticket writer and the model as an autonomous contractor. CrustAgent starts from a different premise: **two asymmetric minds are building one codebase together, and neither is sufficient alone.**

- **The human** holds the living vision, the physical oracle (the running app, the visual feel, the real-world edge cases), and the delete key.
- **The agent** holds the grain of the codebase, the dependency trace, the boring mechanical consistency, and the bottom-up stroke.

That asymmetry is not static—it shifts as the codebase matures and the agent's memory sharpens. CrustAgent is engineered to keep that closed loop tight even when sessions run long, context fills up, or hour-four fatigue sets in.

```mermaid
flowchart LR
  P["1. Premise<br/>Two Minds, Shifting Asymmetry"]
  S["2. Frame<br/>Security Before the Cut"]
  F["3. Engine<br/>Friction Closes the Loop"]
  K["4. Unit<br/>The Atomic Stroke"]
  R["5. Surface<br/>Honest Residue &amp; Molting"]
  M["6. Continuity<br/>Memory as Metabolism"]
  H["7. Ceiling<br/>Harness Against Fatigue"]

  P --> S --> F --> K --> R --> M --> H
  M -.->|"Cold-Boot Truth"| P
```

---

## 1. Security Before the Cut

A security retrofit is the most expensive diff in software engineering—every route, tool, and data path has to be re-touched. CrustAgent builds **features around security, never security around features**.

- Credentials live in your OS Keyring (or an AES-256-GCM encrypted `vault.enc` fallback) inside Rust—isolated from presentation surfaces, logs, and tool outputs by construction.
- Filesystem canonicalization, symlink checks, `.git/**` protection, command prefix injection checks, and network SSRF blocks run *before* convenience.
- When a guardrail creates friction during legitimate work, CrustAgent treats that pain as a design signal to build a narrow, safe doorway (like the enum-restricted `brain_core_file` tool)—never as an excuse to widen `WorkspaceBoundary`.

## 2. Collaborative Friction Closes the Loop

Agreement is cheap; it can also be silently wrong. Disagreement costs attention, which makes it the only reliable detector of drift.

- When the agent proposes a shortcut that weakens a boundary to silence a symptom, the human stops it cold.
- When a request hides a physical contradiction in the codebase, the agent surfaces concrete **Option A vs. Option B** trade-offs *before* cutting code instead of praising mutually exclusive choices.

CrustAgent's authority hierarchy—**explicit user spec > active plan > live reference code > agent inference**—paired with inline `ask_question` cards and the 4-option Permission Gate makes disagreement **cheap to invoke and expensive to skip**.

::: tip Friction paid up front is the cheapest form of correctness
Silent compliance feels fast in the moment and costs a week of untangling later. CrustAgent is tuned to surface seams before they harden into bugs.
:::

## 3. The Atomic Stroke

The loop closes on a single verifiable stroke rather than monolithic multi-file sweeps:

1. **Read the grain before cutting** — trace actual file bodies, callers, and `#[cfg(test)]` tails instead of guessing from names.
2. **Check the floor first** — verify the simplest physical cause before inventing elaborate theories.
3. **Build bottom-up** — land storage/security primitives and unit tests before UI chrome or orchestration sits on top.
4. **Correct mid-stroke** — inspection and writing are the same act; fix wrongness immediately instead of deferring load-bearing defects.
5. **Build for the delete key** — keep code files under ~300 lines with flat control flow so modules stay easy to replace.
6. **Verify twice** — compiler and unit tests prove structural invariants; the human's live runtime pass proves real-world truth.

## 4. Honest Residue & Molting

Every stroke leaves residue: plans, docs, trails. **Docs bow to code.** Shipped behavior is reconciled against the actual diff so documentation remains a truthful map rather than a museum of old intentions. Completed stage scaffolding molts to Git history so the active workspace stays clean.

## 5. Memory as a Metabolism (Not an Infinite Attic)

Every new session boots a fresh model instance cold. Raw transcripts blow up token budgets, while flattering summaries erase the exact failure scars that taught the lesson. CrustAgent therefore treats memory as a **metabolism** with two complementary layers:

1. **Built-in Harness Metabolism (`~/.crustagent/brain/`):**
   - **Trail (`story.md` & `myStory.md`):** Present-tense narration of what was traced, what broke, what was corrected, and what remains unverified.
   - **Reflect (`story_reflect`):** Reconciles open story claims against live verified files.
   - **Promote (`global/promoted.md`):** Graduates verified invariants into cross-project habits.
   - **Dream (`/dream` Background Dreamer):** Offline read-only synthesis across sessions surfacing pattern and cleanup proposals for your approval.
   - **Clean Forgetting (`brain_forget` vs. `Silent` engrams):** Ephemeral typos and noise are hard-deleted via `brain_forget`, while indexed SQLite FTS5 memory nodes cool gracefully (`Permastore → Hot → Warm → Cold → Silent`) **by correspondence (age, supersession), never by coherence**—preserving conditional negative lessons (*"looks like X, do not change to Y because Z holds"*).
2. **Dogfooded Cognitive Plugins (e.g., `.agents/plugins/proactive-dev-ksd/`):**
   - CrustAgent itself was built using a portable plugin of cognitive skills (`/story`, `/dreaming`, `/waking-up`, `/forgetting`, `/craft-loop-19-rung`) packaged on top of the exact same `SKILL.md` and lifecycle hook primitives available to every user.

## 6. The Harness Is the Answer to Fatigue

Craftsmanship can survive on willpower alone—until late in a hard debugging session. CrustAgent turns hard-won lessons into **deterministic Rust affordances** (`PlanLocked`, `ReconstructionLocked`, `task_evidence` SQLite receipts, `prefix_cache` epoch freezing, and pre-stroke `Compass` checks) so the safest, highest-precision way to build is also the lowest-friction path through the app.
