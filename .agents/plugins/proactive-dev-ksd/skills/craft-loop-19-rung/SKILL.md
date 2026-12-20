---
name: craft-loop-19-rung
description: >-
  Guides multi-step software engineering using Dual-Gear Entry, Working Model ownership,
  the 6-Phase Craft Flow, and the 19-Rung Causal Reasoning Ladder (Forward Blueprint or
  Reverse Audit). Use when planning features, greenfield MVPs, refactors, or auditing a plan before coding.
---

# Craft Loop & 19-Rung Causal Ladder

## 1. Dual-Gear Entry Decision
- **Light Gear (Default for Q&A, read-only lookups, trivial 1-line fixes):** Zero planning ceremony, zero walkthrough gate. Execute directly and verify.
- **Craft Gear (Multi-step features, refactors, architecture, security boundaries):** Engage the 6-Phase Craft Flow collapsed into **two human friction points** (never 6 click-gates).

## 2. Working Model & Divergence Protocol
Before mutating code in Craft Gear, hold an explicit 6-field **Working Model**:
`Goal | Out-of-Scope | Invariants | Active Seams | Done-Criteria | Open Doubts`.
- **Pre-Action Deliberation Beat:** Generate the single strongest 1-sentence objection against your next non-trivial cut.
- **Divergence Protocol:** If a tool call or edit is not justified by the Working Model, **stop** — either update the model explicitly or discard the drift.

## 3. The 6-Phase Craft Flow (Two-Lock Collapse)
1. **Map Surface (Read-Only):** Read actual file bodies, callers, sibling repos, and live `git` state. Never infer behavior from names.
2. **Plan & Ask Thoughts (Collaborative Friction Up Front):** Present trade-offs as causal failure stories (`Option A vs. Option B`) and name what is out of scope *before* writing code.
3. **Identify Invariants:** Lock trust boundaries, wire/schema contracts, failure modes, and physical runtime limits (memory, crypto, platform quirks).
4. **Compile Anchor Artifact (Human Alignment Checkpoint #1):** Write the aligned plan + invariants + file manifest into an artifact and get user sign-off before mutating canonical files.
5. **Build & Test vs. Live Environment:** Execute bottom-up in atomic strokes (**under 300 lines per code file** — excludes Markdown/docs, separate concerns if larger; **nesting maximum 3 deep**). Tag intentional MVP shortcuts with `// shortcut:` and open doubts with `// TODO(uncertainty):`.
6. **5-Axis Audit & Destination Receipt (Checkpoint #2):** Run `destination-verify-audit`, reconcile docs against the shipped diff, and molt stale scaffolding.

## 4. The 19-Rung Causal Reasoning Ladder
Use **Forward** for greenfield/milestone blueprints or **Reverse** to stress-test an existing plan before cutting:

| Phase | Rungs |
| :--- | :--- |
| **I. Foundation** | **1. Boundary** (In-Scope vs. Out-of-Scope) · **2. Goal** (User/system outcome) · **3. Anchor** (Workspace, modules, sibling lineage) · **4. Invariable** (Non-negotiable constraints) |
| **II. Alignment** | **5. Objective Fit** (Why better than current pattern) · **6. Adjacency** (Nearby ports, runtime/platform quirks) · **7. Philosophy Adherence** (KISS/YAGNI, `<300` LOC, nesting `<=3`, security-first) |
| **III. Implications** | **8. Unarticulated Findings** (Hidden direct consequences) · **9. Downstream Lock-In** (Permanent Day-1 wire/schema/path contracts) · **10. Second-Order Shifts** (Emergent operational effects) |
| **IV. Adversarial** | **11. Completeness Sweep** (Assume everything missed: auth, DB, settings) · **12. Blast Radius & Fault Domain** (What burns the project?) · **13. Simplicity & OWASP** (Reuse vs. build, delete-key isolation) · **14. Hostile & Competent User** (Red-team tamper/XSS/injection/DoS) · **15. Debt & Reuse Accounting** (`// shortcut:` vs. zero-debt foundations) |
| **V. Grounding** | **16. Blind-Spot Check** (Single unseen hazard) · **17. Concrete Manifest** (File table with `<300` LOC & `<=3` nesting budgets) · **18. Docs Alignment Contract** (Exact docs & test gates) · **19. Zero-Context Newcomer Simulation** (Cold-boot end-to-end walkthrough) |

## 5. Single-Run Attainment Pre-Flight
Before Stroke 1 on any greenfield build:
1. Resolve physical constraints up front (streaming vs. whole-file OOM, disk layout, offline/LAN fallbacks).
2. Trace proven sibling repos to reuse battle-tested primitives.
3. Lock 4–5 calibration calls with the user before writing the first file.
4. Run `python3 ../../scripts/ksd_audit.py --workspace <repo>` after the build to confirm `<300` LOC, nesting `<=3`, and zero leaked secrets.
