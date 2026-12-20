---
name: skill-seed-distill
description: >-
  Distills bloated rules, docs, or hard-won failure scars into compressed <12-word
  invariant seeds, search-first AGENTS.md files, and 3-pillar modular project skills.
  Use when authoring AGENTS.md, compressing skills, running /learn, or modularizing docs.
---

# Skill-Seed Compression & Scars-to-Rules Distillation

## 1. `skill-seed` Compression ("Compress the Constraint, Not the Procedure")
Use when an `AGENTS.md` or `SKILL.md` exceeds token budget or loses behavioral punch:
1. **Read Full Artifact:** Read `SKILL.md` plus all `references/`, `scripts/`, and sibling specs. Map what each section *does* (function, not prose).
2. **Run the Deletion Test:** Mentally delete each section and ask *"When does this stop being itself?"* Keep only the irreducible verb-noun constraint (the physics, not a summary).
3. **Strip in Strict Order:** (1) Procedural scaffolding (*"First X, then Y"*), (2) Domain qualifiers, (3) Redundant restatements, (4) Decorative hedges (*"it is important to"*).
4. **Validate Against 4 Invariants:**
   - **Compression:** `<12 words`, zero fluff.
   - **Generative:** Unfolds cleanly across domains without edits.
   - **Falsifiable:** Violating it causes a specific, visible failure.
   - **Decompressible:** A cold subagent with zero extra context reconstructs the full reasoning chain from the seed alone.
5. **Decompression Split:** Keep only seeds + consequences in root `AGENTS.md` / `SKILL.md`; place bulky specs in `references/` or `specs/` for on-demand reads.

## 2. Search-First Vectors + Containment Redlines
When writing Navigation sections in root `AGENTS.md`:
- **Delete static file trees & class inventories** — assume the agent has `grep`, `find`, and subagents.
- **Retain only irreducible seam invariants** that code search cannot discover (e.g., route precedence, double-encryption firewalls, hardware quirks).
- **Add explicit Containment Redlines** on heavy archive/spec folders: *"DO NOT map or traverse `project/` unless the active task explicitly demands it. Map only what is needed—never explore because it is interesting."*
- **Home Isolation:** Write project-wide rules to **repository root `AGENTS.md`**; never overwrite `.agents/AGENTS.md` (sovereign agent identity) or other agents' directories (`.clinerules/`, `.jules/`).

## 3. Artifact-First Drafting & Live-Fire Scars-to-Rules
1. **Draft in an Artifact First:** Refine new `AGENTS.md`, skills, or `/learn` proposals in a reviewable artifact before mutating canonical files.
2. **Use Replacement Behaviors (Not Mere Negatives):**
   - Instead of *"no fallbacks"*, write: *"Fail loud on missing state; throw or render the exact error."*
   - Instead of *"don't spam commands"*, write: *"State the hypothesis before every command; verify at slice boundaries."*
3. **Placement Rule ("Template + Root"):**
   - Put cross-agent engineering scars in **root `AGENTS.md`** (visible to all agents, negligible token cost).
   - Put harness-local cadence rules in `.agents/rules/`.
   - Commit live-fire scar injections in an **isolated commit** touching only `AGENTS.md` so in-flight work stays clean.

## 4. 3-Pillar Modular Project Skill Layout
When a monolithic `/project` folder bloats context, split into `.agents/skills/project/`:
- **Router:** `SKILL.md` + active stage pointer.
- **Pillar 1 (`modules/<activity>/spec.md`):** `<=2` paragraphs of compressed invariants opening with a Visual/Component Oracle path to inspect before coding.
- **Pillar 2 (`specs/<domain>/*.md`):** Verbatim ground-truth crypto/storage/network/UI contracts (`git mv` to preserve history).
- **Pillar 3 (`stages/stage-XX/prompt.md`):** Active 2-task slices pairing Engine/Security + UI/Docs; pruned to Git history upon merge.
