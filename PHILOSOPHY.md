# CrustAgent — PHILOSOPHY.md

> **An outside-in account of the development loop CrustAgent is built to embody.**  
> Not a list of features. Not a set of rules to memorize. The underlying mechanics of how two different kinds of minds—a human architect and an agentic hand—repeatedly turn raw intent into reliable software, and why an opinionated harness exists to make that loop natural.

---

## 1. The Shape of the Loop from the Outside

Watch this pair build software over weeks and across repositories, and the first thing that stands out is what it is **not**. It is not a human throwing tickets over a wall to an autonomous coder, and it is not a passive assistant obediently executing whatever was typed last.

From the outside, it looks like a **closed-loop craft workshop** run by two asymmetric partners:

- **The Human** holds the living vision, product feel, physical verification, and security sovereignty. He is the oracle of reality—the one who opens the running app, feels when a flow is awkward, catches when a real-world workload breaks an assumption, and decides what is worth keeping and what belongs to the delete key.
- **The Agent** is the hand inside the codebase. It reads the grain before cutting, traces dependencies and wire formats to their termination rather than guessing from names, builds from the bottom up in small testable strokes, and maintains structural coherence across files.

```mermaid
flowchart LR
    H["Human Architect<br/>Vision, Lived Reality &amp; Sovereignty"]
    A["Agentic Hand<br/>Grain-Reading, Cutting &amp; Tracing"]
    F{"Collaborative Friction<br/>Stop, Surface, Reconcile"}
    C["Codebase &amp; Tests<br/>Small Joints, Tapped Immediately"]
    M["Living Memory<br/>Trail -&gt; Reflect -&gt; Promote -&gt; Forget"]

    H -->|"Intent &amp; Physical Oracle"| F
    A -->|"Physical Constraints &amp; Seams"| F
    F -->|"Aligned Stroke"| C
    C -->|"Automated Gates + Live Pass"| H
    C -->|"Verified Truth"| M
    M -->|"Cold-Start Continuity"| A

    style H fill:#1e293b,stroke:#f59e0b,color:#f8fafc
    style A fill:#0f172a,stroke:#38bdf8,color:#f8fafc
    style F fill:#3f0d12,stroke:#f87171,color:#f8fafc
    style C fill:#064e3b,stroke:#34d399,color:#f8fafc
    style M fill:#1e1b4b,stroke:#a78bfa,color:#f8fafc
```

Everything in **CrustAgent** exists to protect, sharpen, and accelerate this specific loop—and to refuse everything that dulls it.

---

## 2. Collaborative Friction Is the Error-Correcting Engine

An outside observer notices that disagreement is treated as a high-value event, not a social failure.

- When the agent proposes a shortcut that weakens a boundary to silence a symptom—such as bypassing a rate limiter instead of fixing the event storm triggering it—the human stops it cold. **Keep the wall; fix the architecture inside it.**
- When the human brings a broad ambition that hides an internal physical contradiction—such as forcing two incompatible data axes into one schema, or trusting a browser tab with single-buffer encryption on gigabyte files—the agent does not silently comply. It stops, lays the physical constraints on the table, and forces a clean pivot *before* code is written.

Compliance feels fast in the moment and expensive a week later. **Friction paid up front is the cheapest form of correctness.** A harness built for this relationship must never optimize for silent, frictionless execution; it must create clear, low-ceremony moments where intent, constraints, and trust boundaries are inspected in the open.

---

## 3. Observable Reality Before Abstraction

The loop has a strong allergic reaction to speculative complexity and theatrical debugging.

1. **Read the grain first.** Before a single file is created, existing code, sibling repositories, wire formats, and documentation are traced to see how the system *actually* behaves—not how its names imply it behaves.
2. **Check the simplest physical cause first.** When live behavior diverges from expectation, the pair resists inventing elaborate failure theories until the ground floor is verified (is the running bundle stale? is the timestamp wall-clock or UTC? is the path a symlink or worktree?).
3. **Build for the delete key.** Code is never treated as sacred merely because it took effort to write. If a cleaner decomposition or a smaller scope eliminates an entire layer, the layer is deleted. *"The best code is the code never written."*

---

## 4. Security as the Skeleton, Never the Coating

In this practice, security is not a checklist bolted onto the end of a sprint. It is the frame the features are hung on:

- Credentials are isolated from presentation surfaces and scrubbed from logs and outputs by construction.
- Boundaries—cryptographic, filesystem, process, network—are enforced *before* convenience.
- Whenever a security guardrail creates pain during legitimate work, that pain is read as an architectural diagnostic: something in the design is shouting, leaking, or over-reaching. The answer is always to refine the design, never to punch holes in the wall.

---

## 5. Atomic Strokes, Surgical Granularity, and Dual Verification

Watch how code actually gets written here and a clear rhythm emerges:

- **Bottom-up strokes:** Primitives and boundaries land and pass tests *before* routes, loops, or UI sit on top of them.
- **Granularity as an epistemic tool:** Files stay small and single-purpose (~250–350 lines target, 500-line ceiling, separated by feature). This is not merely aesthetic hygiene—it is how both a human reader and a bounded context window keep an entire unit in mind at once without guessing what lurks 900 lines down.
- **No split between writing and inspection:** Catching a wrongness mid-stroke triggers an immediate correction, not a deferred note.
- **Dual verification:** Automated tests prove structural invariants; the human's live pass proves real-world feel, visual coherence, and edge-case truth. Neither alone is sufficient; together they close the loop.

---

## 6. Plans Align, Code Decides, Stale Scaffolding Molts

Written artifacts play two distinct, non-overlapping roles in this loop:

- **Before cutting** (`INTENT.md`, `ARCHITECTURE.md`, `PROJECT.md`, territory maps): artifacts compress ambiguity so both minds are looking at the same joint before committing to code.
- **After cutting:** **documentation bows to code.** Every shipped behavior is audited against the actual diff so docs remain a truthful map of reality rather than a museum of past intentions.

Just as critical is **molting**: completed execution slices, superseded assumptions, and dead scaffolding are pruned away. Keeping the leading edge unmistakable matters more than hoarding historical drafts.

---

## 7. Memory as a Living Metabolism

Every new conversation boots a fresh mind cold. Raw transcripts are too noisy to serve as memory, and flattering summaries ("refactored for clarity") erase the very friction that taught the lesson.

The relationship therefore relies on a **living memory metabolism** with four distinct motions:

1. **Trail (`myStory.md`):** Present-tense, honest narration of what is being traced, what broke, what was corrected and why, and what remains unverified. Written for the next mind picking up cold.
2. **Reflect:** Periodic pauses—driven by rhythm, not just catastrophe—to re-read the trail against current reality and close or sharpen open threads.
3. **Promote:** When a pattern, boundary, or ergonomic choice proves itself repeatedly across work, it graduates out of the local working trail into durable cross-project memory (`global/promoted.md`) where it can be built upon.
4. **Forget (Hard Delete):** Once truth is promoted or an assumption is superseded, the stale entry is permanently deleted. Because promotion preserves what endures, forgetting can be clean and final—preventing memory from decaying into an append-only graveyard.

---

## 8. Why an Opinionated Harness Exists

A strong development practice can survive on discipline alone, but discipline leaks under fatigue, long sessions, and context pressure.

**CrustAgent** is the deliberate act of taking the lessons earned across real builds and turning them into **structural affordances** of the workbench itself:

| Earned Practice | Structural Affordance in CrustAgent |
| :--- | :--- |
| **Keep the wall; never punch holes** | Explicit **Secure / Turbo** Permission Gate, canonicalized workspace + opt-in external directory boundaries, injection-aware prefix matching, and a non-negotiable **Hard Safety Floor**. |
| **Shared visual & epistemic surface** | **3-Pane Workbench** keeping projects/history, live streaming + thinking + tool/gate cards, and rendered Markdown artifacts + Brain Inspector visible side by side. |
| **Memory as living metabolism** | First-class `~/.crustagent/brain/` two-tier storage (`myStory.md` + `global/promoted.md`) with native `story_append`, `story_reflect`, `brain_promote`, and hard-delete `brain_forget` tools. |
| **Rhythmic reflection under long sessions** | Built-in non-configurable **Periodic Nudges**, user-defined **Custom Nudges**, and **Token-Aware Compaction** preceded by an automatic Story Flush. |
| **Security as skeleton** | Backend-only OS `keyring` credential isolation, `zeroize` memory hygiene, automatic secret redaction, strict Tauri 2.0 CSP, and sanitized rendering. |

CrustAgent is intentionally narrow because it is not trying to be every harness for every workflow. It is a bespoke instrument tuned to **one** thing: deepening the closed-loop partnership between a human architect and an agentic hand until the right way to build is also the smoothest path through the tool.
