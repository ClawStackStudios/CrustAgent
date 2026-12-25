# Harness-Agnostic Brain SOP (`proactive-dev-ksd`)

> Single source of truth for `.agents/brain/` layout, canonical file headers, exclusive write ownership, and cold-boot loading priority across any harness.

## 1. The 12-File Invariable Brain Contract

Every skill, subagent, hook, and CLI script in `proactive-dev-ksd` reads and writes **exact, case-sensitive paths** under `.agents/brain/`:

### Zone 1 — Root Cognitive Registers (`.agents/brain/` — 8 Files)
| Canonical Path | Role | Mutability | Exclusive Writer(s) | Cold-Boot Load |
| :--- | :--- | :--- | :--- | :--- |
| `.agents/brain/activeContext.md` | Working memory (~3–4 active chunks + `/wake` priming) | Mutable (evict-before-write) | `/memory`, `/wake`, `/forget` | **Always** |
| `.agents/brain/myStory.md` | Autobiographical narrative (`DRAFT`s → consolidated + append-only reconsolidation; aged consolidated chapters silenced by `/forget`) | Targeted edits only *(replace `DRAFT` during `/dream`; silence `>30d` chapters outside latest 5 during `/forget`; never full-file overwrite)* | `/story`, `/dream`, `/forget` | **Always** (tail/recent) |
| `.agents/brain/myStory_archive.md` | Verbatim pre-consolidation hippocampal `DRAFT` archive | Append-only / Read-only history | `/dream` | **Never auto-load** |
| `.agents/brain/decisionsMade.md` | Primary structured choice, source-monitoring & felt-reason ledger | Append-only | `/story` *(+ `/deep-learning` calibration)* | **Recent / post-compaction** |
| `.agents/brain/dreamLog.md` | Associative offline dream narrative (*smoke*) | Append-only | `/dream` | **On-demand** |
| `.agents/brain/dreamLearnings.md` | Structural NREM/REM residue + `woven:` status tags (*fire*) | Append-only *(in-place `woven:` tagging)* | `/dream` (append), `/wake` (tag) | **Probe count only** |
| `.agents/brain/dreamConsolidation.md` | Promotion gate, decay & merge/supersede audit ledger | Append-only | `/dream` | **On-demand** |
| `.agents/brain/dissolved.md` | Git-anchored 1-sentence Silent Engram index (`Latent → Silent`) | Append-only | `/forget` | **NEVER auto-load** *(explicit cue only)* |

### Zone 2 — Crystallized Long-Term Memory (`.agents/brain/long-term/` — 4 Files)
| Canonical Path | Role | Mutability | Exclusive Writer | Cold-Boot Load |
| :--- | :--- | :--- | :--- | :--- |
| `.agents/brain/long-term/patterns.md` | Ratified architectural & workflow invariants | Append / re-scope / supersede *(never delete)* | **`/dream` only** | `pinned` / Hot (`weight ≥ 3`, `≤30d`) |
| `.agents/brain/long-term/decisions.md` | Durable decision framings (why X beat Y) | Append / re-scope / supersede *(never delete)* | **`/dream` only** | `pinned` / Hot |
| `.agents/brain/long-term/learnings.md` | Multi-cycle engineering sensitivities & heuristics | Append / re-scope / supersede *(never delete)* | **`/dream` only** | `pinned` / Hot |
| `.agents/brain/long-term/constraints.md` | Boundary & wall history (what broke when violated) | Append / re-scope / supersede *(never delete)* | **`/dream` only** | `pinned` / Hot |

## 2. Deterministic Rules & Boundaries
1. **No rogue subdirectories:** Offline dream logs always live in root `.agents/brain/dream{Log,Learnings,Consolidation}.md` — never create `.agents/brain/dreams/`.
2. **Legacy `decision-log.md` compatibility:** If an existing repo contains `.agents/brain/decision-log.md`, read-only passes may read it alongside `decisionsMade.md` (combined count `>= 3` enables full `/dream` mode), but it is **never** required as a prerequisite and **never** scaffolded in new repos.
3. **Append-only overwrite protection:** Never overwrite existing non-empty append-only root registers or `.agents/brain/long-term/*.md` with full-file replacement (`PreToolUse` denies `write_to_file(Overwrite=true)` on them).
4. **Self-contained local Brain Git repo (Dual-Git Architecture):** `.agents/brain/` is versioned in its **own independent local Git repository** (`git -C .agents/brain ...`) and listed in the parent project's `.gitignore` so pushing project code never leaks private brain history, while `/forget` and `/remember` branch, commit, and recover purely inside `.agents/brain/`. Run `python3 <plugin>/scripts/brain_init.py --workspace <repo>` to idempotently scaffold all 12 canonical files, initialize `.agents/brain/.git`, and add `.agents/brain/` to `.gitignore`.
5. **Deferred tiers:** External project world-model files (`.agents/brain/project/`) are intentionally deferred from the core cognitive plugin contract until the core brain is fully settled.
