# Durable Decision Framings

> Shaped framings of why X beat Y and what makes the choice legible. Exclusive writer: `/dream` (post-approval). Never delete; re-scope or supersede.

## Deterministic Floor Over Prose Compliance
**weight**: 7 | **last validated**: 2026-12-31 | **first observed**: 2026-12-16 | **pinned**: false

Enforce load-bearing invariants—task verification receipts, `<300` LOC code limits, commit attribution trailers, LTM immutability, and brain path hygiene—via deterministic code hooks, tests, or SQLite receipts rather than trusting model prose compliance across compaction or smaller models. Reserve system prompts for soft, higher-level phrasing on top of that floor.

**History:**
- 2026-12-16: Grounded `task_list.md` verification in SQLite `tool_runs` receipts (`task_evidence.rs`) and enforced `<300` LOC / `≤3` nesting via `code_metrics.py` (`13/13` tests passing).
- 2026-12-22: Replaced prompt-only commit attribution with scoped `GIT_CONFIG_*` hooks injecting `User-Intention:` + `Co-Authored-By:` trailers, leaving `Execution:` bullets in `CORE_SYSTEM_PROMPT`.
- 2026-12-23: Locked the 12-file Core Brain Contract with a static path-hygiene regression test (`test_brain_contract.py`) instead of prose reminders.
- 2026-12-23: Extended `is_append_only_brain_file` in `hook_common.py` to block `Overwrite=true` on `long-term/*.md` and `decision-log.md`.
- 2026-12-25: Locked `f64::NAN`, `Refusal`/`Unknown`, and blank `context_snapshot` guards in `Gephyros` Rust code rather than trusting prompt compliance (`595a26b`).
- 2026-12-28: Enforced the fixed `4,000`-char `USER.md` cap and UTF-8-safe `75/25` trimming deterministically inside `brain_core_file` and `bootstrap_budget.rs` (`40f7cb8`).

**Shaped perspective:** This holds because probabilistic prose instructions drift under context compaction, haste, and smaller models, whereas code gates fail loudly and uniformly on every execution. It would break if a hook became overly rigid, silenced legitimate overrides, or duplicated checks without a clear human-readable failure message. What it costs to maintain is small, focused hook/test seams (`hook_common.py`, `git_attribution.rs`, `test_brain_contract.py`) and keeping them within the 300-LOC modularity budget.
