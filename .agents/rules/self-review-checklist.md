---
trigger: manual
description: Pre-commit Self-Review Checklist v1 distilled from /deep-learning (2026-12-25). Living ratchet document.
---

# Self-Review Checklist (v1)

*Last updated: 2026-12-25. Prior version: none (first `/deep-learning` pass).*

- [ ] Did I read the `#[cfg(test)]` tail of every file whose signature I changed? → *Secondary-Consumer Blindness*
- [ ] Did I grep allowlists, hardcoded `home.join(...)`, and template strings after moving a path? → *Secondary-Consumer Blindness*
- [ ] After `git add` (especially with pathspecs/excludes), did I verify `git status --short` for left-behind new files? → *Secondary-Consumer Blindness*
- [ ] Do all `Refusal`/`Unknown`/timeout paths return an explicit `NoSignal` rather than `Aligned` / `Ok(())`? → *Silent Absence Masking*
- [ ] Are all float thresholds guarded with `is_finite()` (never raw `NaN < x`)? → *Silent Absence Masking*
- [ ] Does `Default` on health/gate structs represent the *healthy/safe* baseline? → *Silent Absence Masking*
- [ ] Did I check the actual panic site / stack trace instead of patching a symptom speculatively? → *Unverified Root Cause*
- [ ] After compressing a spec/skill/prompt, did I re-verify boundary invariants (e.g., `"I"` = agent, opaque receipts)? → *Boundary Compression Loss*
- [ ] Did I confirm `git branch --show-current` before committing on a multi-turn session? → *Environment Interference*
- [ ] If a `target/` lock blocks tests, did I report verification honestly as unrun without killing the user's `tauri dev`? → *Environment Interference*
- [ ] Are all touched/new code files `<300` LOC and nesting `≤3`? → *Rule-Size Drift*
- [ ] Does my stated `Confidence` match the highest *actually executed* verification layer (`medium` if live UI/OS unrun)? → *Flat-Confidence Bias*
