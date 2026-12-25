# CrustAgent — PHILOSOPHY

## 1. The Premise

Two minds are building one artifact. Neither is sufficient alone.

The human holds the living vision, the physical oracle, and the delete key. The agent holds the grain of the codebase, the dependency trace, and the bottom-up stroke. They are asymmetric partners, not a manager and a worker, and the relationship is not static — the asymmetry shifts as the hand gets better and the oracle's role narrows. A lasting philosophy has to account for that shift, not freeze it.

Everything below follows from this single fact: **one artifact, two incomplete minds, a loop that must close on every stroke.**

```mermaid
flowchart LR
    P["1. Premise<br/>Two Minds, Shifting Asymmetry"]
    S["2. Frame<br/>Security Before the Cut"]
    F["3. Engine<br/>Friction Closes the Loop"]
    K["4. Unit<br/>The Stroke (Before · During · After)"]
    R["5. Surface<br/>Honest Residue &amp; Molting"]
    M["6. Continuity<br/>Memory as Metabolism"]
    H["7. Ceiling<br/>Harness Against Fatigue"]

    P --> S --> F --> K --> R --> M --> H
    M -.->|"Cold-Boot Truth"| P

    style P fill:#1e293b,stroke:#f59e0b,color:#f8fafc
    style S fill:#172554,stroke:#60a5fa,color:#f8fafc
    style F fill:#3f0d12,stroke:#f87171,color:#f8fafc
    style K fill:#064e3b,stroke:#34d399,color:#f8fafc
    style R fill:#292524,stroke:#fbbf24,color:#f8fafc
    style M fill:#1e1b4b,stroke:#a78bfa,color:#f8fafc
    style H fill:#0f172a,stroke:#38bdf8,color:#f8fafc
```

## 2. The Frame: Security Before the Cut

The stroke does not happen in a vacuum. It happens inside boundaries decided *before* the stroke is made, not bolted on after.

Credentials are isolated from presentation surfaces, logs, and outputs by construction. Boundaries — cryptographic, filesystem, process, network — are enforced before convenience. When a security guardrail creates pain during legitimate work, that pain is read as a diagnostic: something in the design is shouting, leaking, or over-reaching. The answer is to refine the design, never to punch holes in the wall.

Security is not the coating applied at the end. It is the frame the features are hung on.

## 3. The Engine: Friction Closes the Loop

If two minds are building one thing, the moment they disagree is the highest-value moment in the session. Agreement is cheap; it can be wrong. Disagreement costs attention, which makes it the only thing that reliably catches silent drift.

- When the agent proposes a shortcut that weakens a boundary to silence a symptom, the human stops it cold.
- When the human brings an ambition that hides a physical contradiction, the agent does not silently comply — it lays the constraint on the table and forces a clean pivot *before* code is written.

Compliance feels fast in the moment and costs a week later. The harness must never optimize for frictionless execution. It must make disagreement *cheap to invoke and expensive to skip*, creating low-ceremony moments where intent, constraints, and trust boundaries are inspected in the open. **Friction paid up front is the cheapest form of correctness.**

## 4. The Unit: The Stroke

The loop closes on a single stroke: one aligned action that both minds can verify before the next begins. Every habit of the craft sits on that atom — before, during, and after the cut.

**Read the grain before cutting.** Existing code, sibling repositories, wire formats, and documentation are traced to how the system *actually* behaves, not what its names imply. No file is created until the joint is understood.

**Check the floor first.** When live behavior diverges from expectation, the simplest physical cause is verified before any elaborate failure theory is invented. Stale bundle. Wall clock vs. UTC. Symlink vs. worktree. Ground floor before ceiling.

**Build bottom-up, in one pass.** Primitives and boundaries land and pass tests before routes, loops, or UI sit on top. Units stay small enough that a human reader and a bounded context window can hold the whole thing in mind at once without guessing what lurks downstream.

**Correct mid-stroke.** There is no split between writing and inspection. Catching a wrongness while cutting triggers an immediate correction, not a deferred note for a later pass.

**Build for the delete key.** Code is never sacred because it took effort to write. If a cleaner decomposition eliminates a layer, the layer is deleted. The best code is the code never written.

**Verify twice — and stay humble about the third category.** Automated gates prove structural invariants. The human's live pass proves real-world feel, visual coherence, and edge-case truth. Neither alone closes the loop. Even together, they can miss failures that only surface over time, under concurrency, or through silent drift. Shipped truth is verified truth, never permanent immunity.

## 5. The Surface: Honest Residue

Every stroke leaves residue: plans, docs, scaffolding. The residue must be as honest as the stroke, or the next stroke is built on a lie.

**Before cutting**, written artifacts compress ambiguity so both minds are looking at the same joint. **After cutting**, documentation bows to code. Shipped behavior is audited against the actual diff so docs stay a truthful map of reality rather than a museum of past intentions.

**Molting is mandatory.** Completed execution slices, superseded assumptions, and dead scaffolding are pruned away. Hoarding historical drafts is a form of lying by omission; the leading edge must remain unmistakable.

## 6. Continuity: Memory Is a Metabolism

Every new conversation boots a fresh mind cold. Raw transcripts are too noisy. Flattering summaries erase the very friction that taught the lesson. The relationship therefore runs on a metabolism with four motions:

- **Trail.** Present-tense, honest narration of what is being traced, what broke, what was corrected and why, and what remains unverified. Written for the next mind picking up cold.
- **Reflect.** Periodic pauses — driven by rhythm, not just catastrophe — to re-read the trail against current reality and sharpen or close open threads.
- **Promote.** When a pattern, boundary, or ergonomic choice proves itself repeatedly across work, it graduates from the local trail into durable cross-project memory.
- **Forget.** Once truth is promoted or an assumption is superseded, the stale entry is hard-deleted. Promotion preserves what endures; forgetting can be clean and final. Memory that only appends decays into a graveyard.

## 7. The Ceiling: The Harness Is the Answer to Fatigue

A strong practice can survive on discipline alone. Discipline leaks under fatigue, long sessions, and context pressure.

**CrustAgent** is the deliberate act of taking the lessons earned across real builds and turning them into structural affordances — so the right way to build is also the smoothest path through the tool.

The harness does not add capability. It removes the cost of doing the right thing. It keeps the frame non-negotiable without ceremony, makes friction cheap to invoke, keeps the grain visible, leaves the delete key within reach, and forces memory to metabolize.

It is intentionally narrow. It is not every harness for every workflow. It is a bespoke instrument tuned to one thing: deepening the closed-loop partnership until the philosophy is indistinguishable from the path of least resistance.
