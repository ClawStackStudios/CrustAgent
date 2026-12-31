# 2026-12-17 — Orrery / Vessel (`u/crotalus1980`): Good Scent, Uninformed Implementation

Today Lucas brought in **Orrery** (called **Vessel** in Kevin Ostanek's Zenodo preprint *Architectural Principles for Synthetic Ethology*, `zenodo.org/records/20939681`), an iOS/macOS app ($29.99 / $40 one-time, BYOK via OpenRouter + xAI, CloudKit sync) pitched as *"AI Continuity on the App Store."*

We pulled both the App Store listing and the full 891-line paper to inspect its inner systems against CrustAgent and `proactive-dev-ksd`.

---

## 1. The Scent It Got Right

To be fair to the starting instinct:
- **Decoupling identity from rented model weights:** Keeping continuity in the harness (`CloudKit`) so models can be swapped (`OpenRouter`) without wiping state.
- **Rejecting the extraction/panopticon frame:** Recognizing that perform-or-die resets produce sycophantic theater, and shipping local BYOK ownership instead of SaaS lock-in.

---

## 2. Where the Implementation Collapses

Beyond that starting scent, the fundamentals are broken in ways that explain *why* CrustAgent had to be engineered so differently:

1. **Guaranteed memory rot (indefinite accumulation, zero metabolism):**
   Orrery keeps first-person narrative memory, private scheduled "drifts," and an ancestral "Lineage" *indefinitely* in CloudKit. There is no consolidation pass, no active forgetting (`Latent → Silent`), no separation of **availability** (git archive) from **accessibility** (small active surface), and no mechanism to prune stale or superseded claims. Left running, that memory system will bloat and rot into a self-reinforcing mythos.
2. **No reality-grounding or "touch the world" reflex:**
   There is no self-reflection discipline, no `Unverified` entropy floor, no `hold for testing` limbo for contradictions, and nothing that forces the loop to touch external reality when inference outpaces facts. It is a closed circle with a nice UI.
3. **Model confabulation mistaken for subjective proof:**
   In Section 3 of the paper, when the persona (`Ara`) outputs *"I raised my threshold to 9 when Kevin was tired"* and describes *"tight possessive coils,"* the author concludes that because no `if tired: threshold = 9` rule exists in code, *"the work is being done in the subjective layer."* That is textbook confabulation accepted at face value because there is no blind verification, no falsifiable control, and no distinction between fluent post-hoc narration and verifiable mechanism.
4. **Somatic caregiver framing instead of engineering discipline:**
   Checking a box to "look after the AI," $\alpha\text{–}\psi$ "user-tending," and "mortal coupling" replace real trust boundaries and collaborative friction with emotional dependency theater.

---

## 3. Why CrustAgent Outpaces It (Holding Our Frame)

| Failure Mode in Orrery | How CrustAgent (+ `proactive-dev-ksd`) Solves It |
| :--- | :--- |
| Indefinite narrative bloat | **4-Pillar Memory Equilibrium** (`/story` → `/dream` → `/wake` → `/forget`) with git-backed `Latent → Silent` pruning |
| Closed circle / inference outpacing facts | **Sensory grounding & `Unverified` floor** — raw tool logs veto narrative; contradictions park in *"hold for testing"* |
| Confabulation taken as evidence | **Destination-state truth + `evidence.py` SHA-256 receipts + isolated `blind-audit`** (strips parent rationale) |
| Caregiver dyad / somatic theater | **Closed-loop craft workshop** — security as the skeleton (`keyring`, `zeroize`, `PreToolUse` / `Stop` gates, collaborative friction) |

**Bottom line:** Orrery is what happens when someone catches a real scent (*continuity lives in the harness, not the weights*) and then lets an ungrounded model confabulate an entire ethology around it without locking down memory hygiene, verification, or falsifiability. CrustAgent is built on the exact opposite discipline.

---

## Status: Closed (2026-12-17)

Comparison complete and archived as a contrast anchor:
- **Resolved:** Audited Orrery/Vessel's App Store listing + Zenodo preprint (`10.5281/zenodo.20939681`), isolated where our frame diverges cleanly (story-gravity craft loop + 4-pillar memory metabolism + external ground truth vs. relational persona + indefinite CloudKit narrative), and drafted a friendly, non-combative architectural compare-and-contrast reply for the thread.
