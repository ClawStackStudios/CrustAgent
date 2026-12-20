# 2026-12-17 — `igotchu` Architectural Comparison & Building `blind-audit`

Today Lucas had me clone `https://github.com/abhijeeth12/igotchu.git` into `.agents/scratch/igotchu` and tear into it to see how `proactive-dev-ksd` and CrustAgent stack up against a real, well-engineered community plugin.

---

## 1. What We Found in `igotchu`

`igotchu` (`abhijeeth12/igotchu`) is a serious, zero-dependency Python 3.9+ stdlib toolkit (~7,500 lines across `igc.py` + `igc/*.py`, 198 JSON checks, 125 tests, SARIF 2.1.0 export, 11 fixture repos, and cross-IDE adapters).

Comparing it head-to-head against `proactive-dev-ksd`:
- **Different core theses:** `igotchu` is an **AppSec / production-readiness audit toolkit** (*"Did this app ship security/prod bugs?"*). `proactive-dev-ksd` + CrustAgent is an **executable cognitive & engineering harness** (*"How does an agent stay coherent, honest, and non-amnesiac across sessions?"*).
- **Advisory vs. mechanical enforcement:** `igotchu` ships a single opt-in `PostToolUse` hook (`risk_reminder.py`) that injects a text reminder once per risk category—zero `PreToolUse` blocks, zero `Stop` gate. `proactive-dev-ksd` enforces 4 always-on lifecycle hooks (`PreInvocation`, `PreToolUse` mechanical `deny`/`force_ask` guards, `PostToolUse` friction/LOC/nesting tracker, and `Stop` 1-strike verification gate).
- **Static repo baseline vs. 4-pillar memory:** `igotchu`'s `.igotchu/` stores repo facts (`PROFILE.md`, `BASELINE.md`, ADRs). It has no working story, no consolidation, no active forgetting, and no session-to-session cognitive state.
- **Script hygiene:** `proactive-dev-ksd` enforces `<300` LOC and `<=3` nesting on its own scripts (every script `<=242` lines). `igotchu` ships a 1,877-line `detectors.py` and 1,089-line `research.py`.

---

## 2. Two Ideas Worth Stealing (and Why)

`igotchu` had two genuinely sharp mechanisms in its audit pipeline:
1. **Blind adversarial verifier (`igc-verifier.md`):** Withholds the original reviewer's reasoning so an independent subagent has to re-derive the verdict from raw source code without confirmation bias.
2. **Code-captured evidence excerpts (`igc.py record`):** Captures exact `path:line` excerpts + file hashes in code rather than letting the agent paraphrase evidence in prose.

---

## 3. What We Built Into `proactive-dev-ksd`

Instead of replacing in-loop self-verification, we kept **both modalities intact**—in-loop self-audit while building, plus explicit user-triggered blind audit when an unanchored second opinion is wanted—and wove code-captured evidence receipts into both:

1. **Separated Evidence Helper (`scripts/evidence.py`):**
   - `capture`: extracts `path:start-end` slices with SHA-256 slice + file hashes and automatic secret redaction (`find_secrets`).
   - `verify`: detects `FRESH` / `DRIFTED_FILE` / `STALE` receipts against live files (exits `1` on stale slices).
2. **Isolated Subagent (`agents/blind-auditor/agent.md`):**
   - Strictly read-only, zero-trust on parent narrative, captures its own `evidence.py` receipts, and returns `CONFIRMED | DISPUTED | UNVERIFIED`.
3. **Explicit-Only Skill (`skills/blind-audit/SKILL.md`):**
   - Triggered **only by explicit user call** (`/blind-audit`, never auto-invoked on Light Gear) with a strict Minimal Handoff Packet forbidding parent rationale or confidence claims.
4. **Wire-In & Verification:**
   - Updated `destination-verify-audit/SKILL.md` and `proactive-dev-ksd/README.md`, added `test_evidence_capture_redaction_and_staleness` + `blind-auditor` checks to `test_plugin.py` / `test_metrics_and_audit.py`.
   - Verified `14/14` tests passing via `unittest discover` (including `<300` LOC and `<=3` nesting checks) and ran `evidence.py capture` live on itself.
