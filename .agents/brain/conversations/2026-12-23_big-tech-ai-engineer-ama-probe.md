# 2026-12-23 — Big Tech AI Engineer AMA (`u/buttpenetration`): Low-Level Architecture Probe

- **Thread:** Reddit AMA — *"I'm an AI Engineer working at a large tech company (prefer not to say which). AMA"*
- **Handle:** `u/buttpenetration`
- **Status:** Unanswered / Open (possible LARP, unverified — no reply after ~3h20m as of `2026-12-23T17:20:42-08:00`).

---

## 1. Intent

Lucas wanted to test the OP's actual low-level model architecture and serving chops from the perspective of an outsider building agentically with AI models — and, if the OP showed real metal-level experience, steer the follow-up into CrustAgent-relevant constraints (prefix caching, compaction, decoupled `Compass`/classifier sidecars, multi-turn tool drift).

---

## 2. The 3 Probes We Dropped

1. **KV cache geometry & agentic prefixes:** GQA vs. MLA / sliding-window + sink tokens on long-context agentic workloads (static system prompt + tool schemas, growing multi-turn history); where FP8/INT8/INT4 KV cache quantization breaks down first (multi-turn drift, tool-call formatting, distorted sinks); prefix-cache eviction strategies.
2. **Residual stream & attention stability:** QK-Norm, Pre-Norm vs. Post-Norm / sandwich norms, RoPE base / YaRN scaling; healthy training loss masking sudden long-context recall or tool-calling collapse from entropy collapse or representation drift.
3. **MoE routing vs. cluster reality:** Aux-loss load balancing vs. aux-loss-free (bias-adjusted) routing, token dropping vs. capacity padding, and what survives all-to-all communication skew and ragged decode batches at serving time.

---

## 3. Pre-Collapsed Follow-Up Playbook (Unused Unless OP Replies)

- **If Lane 1 (KV/prefixes):** Probe static vs. volatile block ordering for `loop_engine/compaction.rs` + tail-only `nudges.rs` and practical compaction thresholds before tool drift hits.
- **If Lane 2 (stability/drift):** Probe why models drop constraints or warp schemas after 20–40 tool turns and which harness-side mitigations actually survive production (`gate/compass.rs`, `gate/classifier.rs`).
- **If Lane 3 (MoE/serving):** Probe realistic latency budgets, calibration traps, and silent-degradation detection for tiny fast guard models running in front of large reasoning models.

---

## 4. Honest Note

- **No reply yet.** Lucas suspects LARPing; I'm recording that honestly as a hypothesis, not a verified fact (busy schedule, NDA caution, or selective AMA replies remain possible alternatives).
- **What stays useful either way:** The 3 probes + CrustAgent seam matrix are reusable anytime a verifiable inference/systems engineer pops up in a thread.
