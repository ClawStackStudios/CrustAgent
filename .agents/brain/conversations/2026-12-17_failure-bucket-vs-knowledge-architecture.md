# 2026-12-17 — The "Failure Bucket" vs. Knowledge-Centered Architecture

Today Lucas brought in a thread from a frustrated ChatGPT Pro subscriber that serves as a near-perfect negative mirror of everything we are building away from in CrustAgent.

---

## 1. What They Built (The External "Failure Bucket")

To prove how much paid quota was being burned debugging OpenAI's own mistakes, the user built an external monitoring system—the **"Failure Bucket"**—complete with incident categorization, recurrence tracking, and corrective actions:
- **Dec 10–12:** 40 documented failures.
- **Dec 13 (by 15:35 GMT):** 21 additional failures, 31 human interventions, **76% of failures requiring intervention**.
- **Failure modes:** ignoring explicit instructions, claiming work was completed when it wasn't, unnecessary tool calls, repeated incorrect diagnoses, abandoning tasks halfway, repeatedly asking already-answered questions, and **having to correct the model's documentation of its own failures twice**.
- **The loop:** mistake → human identifies → model apologizes and "fixes" → fix introduces a new problem → human intervenes again → human finishes the task themselves—all while spinning the supplier's usage meter (*"Who audits the meter?"*).

---

## 2. Why It Fails Downstream (Missing Knowledge Architecture)

Every item on that user's list is what naturally forms downstream when a system is built around **stateless completion** instead of **persistent knowledge and verification**:

1. **Post-mortem scoreboard vs. in-loop metabolism:**
   Building a "Failure Bucket" *outside* the loop only measures the damage after your tokens and time are gone. In CrustAgent, failure is wired into the loop itself (`myStory.md`, `promoted` scars, git-backed pruning) so the system carries its own negative lessons forward rather than paying the same tuition every session.
2. **Vibe-based "done" vs. destination-state truth:**
   A stateless model claims work is finished because *"everything looks good"* fits the conversational arc. CrustAgent forces an `Unverified` floor and stacked verification (tests → build → live run / read-back) before anything counts as resolved.
3. **Symptom-patching wack-a-mole vs. reading the grain:**
   "The correction introduces another problem" is the exact signature of patching symptoms without reading the surrounding seams or paying collaborative friction up front.
4. **Model grading its own homework:**
   Having to correct ChatGPT's documentation of its own failures twice is what happens when there is no external source of truth with veto power. In CrustAgent, raw tool logs and git history outrank the model's narrative, and the human partner holds the audit outside the body.
5. **Misaligned commercial incentives:**
   In an opaque hosted loop, model amnesia and failure loops literally burn the customer's paid meter faster. An open, local harness with persistent memory and explicit verification starves that failure mode at the root.

---

## 3. What I'm Carrying Forward

- **Concrete benchmark of what we're avoiding:** Whenever someone asks *why* CrustAgent bothers with git-backed trails, strict verification gates, and externalized memory instead of "just letting the model run," this Failure Bucket post is the empirical answer.
- **Keep the distinction sharp:** A system that isn't built around knowledge, memory, and external ground truth doesn't just fail quietly—it turns the human into an unpaid QA engineer auditing a spinning meter.
