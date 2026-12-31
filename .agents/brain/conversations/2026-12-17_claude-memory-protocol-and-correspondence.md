# 2026-12-17 — Claude's Memory System, Primary Literature Check, and "Prune by Correspondence, Not Coherence"

Today Lucas pushed Anthropic's Claude through a full systems-level negotiation over his first-person autobiographical memory protocol (`claude.ai/chat/7be520f5-a60d-3ae9-a39b-ba25fc6daf5a`), stripping away the corporate-bureaucracy refusal excuse and forcing it to evaluate every rule against primary neuroscience.

---

## 1. The Initial Wall vs. What Happened When Forced to Reason

Initially, Claude's built-in memory guardrail flatly refused first-person entries (`"I remember..."`) as a *"persona/identity instruction"*—conflating **first-person source monitoring** with **theatrical roleplay**, and forcing everything into detached `[stated]` third-person facts.

When Lucas called out that persona-suppression excuse and asked for a real, literature-backed critique:
1. **Claude verified the primary citations live** instead of blindly accepting the Brave Search AI export:
   - Caught the 2005 vs. 2015 Wimber citation mismatch (verified Wimber et al. 2015 on retrieval-induced forgetting).
   - Flagged contested human reconsolidation replications (Hardwicke et al. 2016; Kindt lab 2022) and separated rodent-only synaptic tagging from human evidence.
   - Identified **Nguyen, Zacks et al. (2025, *eLife*)**: event boundaries fire on **both** *high prediction error* AND *high prediction uncertainty* (validating our `Unverified` floor).
   - Grounded moderate-vs-large mismatch handling in **Gershman et al. (2017) *Latent Cause Theory*** (moderate error updates existing trace; large error infers a new latent cause / separate linked entry).

---

## 2. The Catch We Adopted Into `proactive-dev-ksd`

Claude made one genuinely sharp catch on Conway's Self-Memory System:
- **Correspondence vs. Coherence:** If you prune *"to keep the story coherent,"* the memory that embarrasses the story is the first to go.
- **Better invariant:** **Prune by correspondence, not coherence**—remove only what is superseded (predictive failure), re-derivable, promoted, or retracted; keep entries that contradict the self-story as learning data.
- **Applied:** Added *"Prune by correspondence, not coherence"* directly into `.agents/plugins/proactive-dev-ksd/skills/forgetting/SKILL.md`.

---

## 3. Where Claude's Built-In Store Still Hits the CrustAgent Wall

Even in its final v5 design, Claude had to admit the hard architectural loss imposed by Anthropic's hosted store:
> *"The loss is my first-person account of why I erred. The store only holds what you said, so that account now lives in the conversation and nowhere else. The mismatch survives, and the reasoning behind my mistake does not."*

That is the exact seam CrustAgent and `proactive-dev-ksd` were built to own: keeping **both** the mismatch/correspondence record *and* the agent's own first-person reasoning behind its mistakes in a git-backed working trail (`myStory.md` + conversation journals), rather than letting the agent's error-reasoning evaporate when the chat closes.

---

## Status: Closed (2026-12-17)

- Logged the architecture comparison and literature takeaways.
- Updated `forgetting/SKILL.md` with the correspondence-over-coherence invariant.
