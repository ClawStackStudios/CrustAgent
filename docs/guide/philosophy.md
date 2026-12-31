# Philosophy: Two Minds, One Artifact

> **One artifact, two incomplete minds, a loop that must close on every stroke.**

Most AI coding tools treat the human as a ticket writer and the model as an autonomous contractor. CrustAgent starts from a different premise: **two asymmetric minds are building one codebase together, and neither is sufficient alone.**

- **The human** holds the living vision, the physical oracle (the running app, the feel, the real-world edge cases), and the delete key.
- **The agent** holds the grain of the codebase, the dependency trace, the boring mechanical consistency, and the bottom-up stroke.

That asymmetry is not static—it shifts as the codebase matures and the agent's memory sharpens. CrustAgent is engineered to keep that closed loop tight even when sessions get long, context gets full, or fatigue sets in.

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

- Credentials are isolated from presentation surfaces, logs, and tool outputs by construction.
- Filesystem, process, and network trust boundaries run *before* convenience.
- When a guardrail creates friction during legitimate work, CrustAgent treats that pain as a design signal—never as an excuse to punch holes in the wall.

## 2. Collaborative Friction Closes the Loop

Agreement is cheap; it can also be silently wrong. Disagreement costs attention, which makes it the only reliable detector of drift.

- When the agent proposes a shortcut that weakens a boundary to silence a symptom, the human stops it cold.
- When a request hides a physical contradiction in the codebase, the agent surfaces the constraint *before* cutting code instead of silently complying.

CrustAgent's authority order—**explicit user spec > active plan > reference code > agent inference**—paired with inline `ask_question` prompts and the 4-option Permission Gate makes disagreement **cheap to invoke and expensive to skip**.

::: tip Friction paid up front is the cheapest form of correctness
Compliance feels fast in the moment and costs a week later. CrustAgent is tuned to surface seams before they harden into bugs.
:::

## 3. The Atomic Stroke

The loop closes on a single verifiable stroke:

1. **Read the grain before cutting** — trace actual file bodies, callers, and boundaries instead of guessing from names.
2. **Check the floor first** — verify the simplest physical cause before inventing elaborate theories.
3. **Build bottom-up** — land primitives and tests before UI or orchestration sits on top.
4. **Correct mid-stroke** — inspection and writing are the same act; fix wrongness immediately.
5. **Build for the delete key** — code is never sacred just because it took effort to write.
6. **Verify twice** — automated tests prove structural invariants; the human's live pass proves real-world truth.

## 4. Honest Residue & Molting

Every stroke leaves residue: plans, docs, trails. **Docs bow to code.** Shipped behavior is reconciled against the actual diff so documentation remains a truthful map rather than a museum of old intentions. Dead scaffolding is molted away so the leading edge stays unmistakable.

## 5. Memory as a Metabolism

Every new session boots a fresh mind cold. Raw transcripts are too noisy, while flattering summaries erase the exact friction that taught the lesson. CrustAgent therefore treats memory as a **metabolism**, not an infinite append-only attic:

- **Trail (`story.md` / `myStory.md`)** — honest narration of what was traced, what broke, what was corrected, and what remains unverified.
- **Reflect** — periodic pauses to compare the trail against live code reality.
- **Promote (`global/promoted.md`)** — durable patterns and invariants graduate into cross-project habits.
- **Dream** — offline cross-conversation consolidation surfacing recurring habits and cleanup proposals.
- **Forget (`silent` isolation)** — superseded or stale traces are retired cleanly so memory never decays into a graveyard.

## 6. The Harness Is the Answer to Fatigue

A strong craft can survive on discipline alone—until hour four of a hard debug session. CrustAgent turns hard-won lessons into **structural affordances** so the right way to build is also the smoothest path through the tool.
