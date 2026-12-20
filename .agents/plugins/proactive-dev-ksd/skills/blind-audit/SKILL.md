---
name: blind-audit
description: >-
  Runs an explicit, user-triggered blind adversarial audit using the isolated
  `blind-auditor` subagent and code-captured `path:line` evidence receipts.
  Invoke ONLY when the user explicitly requests `/blind-audit` or asks for an
  independent blind verification of a change, boundary, or claim.
---

# Blind Adversarial Audit (`/blind-audit`)

> **Trigger Rule:** Strictly **explicit user call only** — never auto-invoked on Light Gear or routine Craft strokes. Routine in-loop self-verification belongs in `destination-verify-audit`.

## 1. Dual-Modality Division of Labor
- **Self-Audit (`destination-verify-audit`):** The active agent holds the spatial mental model of what changed and verifies its own work continuously while cutting, capturing `path:start-end` receipts via `evidence.py`.
- **Blind Audit (`/blind-audit`):** When the user explicitly asks for an unanchored second opinion, the active agent **strips its own reasoning** and dispatches `blind-auditor` in an isolated context to re-derive the verdict from raw code and invariants alone.

## 2. Minimal Handoff Packet (Preventing Prompt Leakage)
Never pass your hypothesis, diagnosis, or confidence claim to `blind-auditor` — that anchors the verifier and destroys blindness.

| Allowed in Handoff | Forbidden in Handoff |
| :--- | :--- |
| Target invariant / acceptance criterion | *"I fixed X by doing Y"* rationale |
| Changed file paths or `git diff` range | Confidence claims (*"all tests pass, looks clean"*) |
| Non-mutating verification command(s) | Prior self-audit summary or excuses |

Invoke `blind-auditor` (via `invoke_subagent` with `TypeName: "blind-auditor"` or `define_subagent` if not auto-discovered, `enable_write_tools: false`).

## 3. Code-Captured Evidence Receipts (`evidence.py`)
Both self-audit and blind-audit use `../../scripts/evidence.py` so claims stay anchored to live file bytes rather than paraphrased memory:

```bash
# Capture hashed path:start-end receipts (auto-redacts secrets)
python3 ../../scripts/evidence.py capture --workspace <repo> src/auth.py:12-45

# Verify saved JSON receipts haven't gone stale after subsequent edits
python3 ../../scripts/evidence.py verify --workspace <repo> receipts.json
```

## 4. Reconciling the Verdict
- **`CONFIRMED`:** Present the captured `path:start-end` receipts and verified command output to the user.
- **`DISPUTED` / `UNVERIFIED`:** Do not argue with the verdict in prose. Re-read the cited lines, fix the root gap (or test the unverified surface), re-capture fresh evidence, and report honestly.
