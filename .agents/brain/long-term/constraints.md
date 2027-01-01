# Long-Term Constraints

> Ratified invariants and security boundaries (weight >= 3). Append-only history; `pinned: true` entries are immune to decay.

## Trust Boundary Separates Human Authority From Agent Autonomy
**weight**: 11 | **last validated**: 2026-12-31 | **first observed**: 2026-12-16 | **pinned**: false

Keep agent execution gated, isolated by default, and `$0`-safe while giving direct human actions clean bypass channels. Never solve user friction or hook failures by weakening agent safety walls.

**History:**
- 2026-12-16: Added dedicated `run_user_terminal_command` IPC bypassing agent gates (keeping env scrubbing/redaction) instead of loosening `Secure` mode.
- 2026-12-16: Left verified `CenterPane.tsx` edits unstaged rather than bypassing a broken `PreToolUse` hook script.
- 2026-12-19: Preserved `Spec 2 §3` plugin-hook isolation by default behind explicit `allow_hooks` opt-in and immutable `System` hooks.
- 2026-12-19: Defaulted async background-task wakeups to next-turn tail injection (`$0` surprise spend), auto-waking only inside active `/goal`.
- 2026-12-20: Pushed back against reviving a retired legacy Cline reflection rule to protect single-source registers and approval gates.
- 2026-12-23: Isolated autonomous `forgetter` onto a bespoke branch with opaque count-only return receipt and extended `hook_common.py` overwrite guard to `long-term/*.md`.
- 2026-12-25: Built `$0`-routine Two-Lane Socratic Conscience in `Gephyros` preserving `Gate` `HardVeto` precedence over advisory signals (`595a26b`).
- 2026-12-28: Added enum-restricted `brain_core_file` (`0600`, symlink-checked, cap-validated, read-only when locked) instead of punching a hole in `WorkspaceBoundary` for `~/.crustagent/` identity files (`40f7cb8`).
- 2026-12-30: Downgraded Compass to advisory soft-nudges in Turbo while preserving Stage 1 `deny` floors, `.git/**` protection, web allowlists, and turn-level web-taint gating on `brain_core_file`/`brain_promote` (`8606f26`).

**Shaped perspective:** This holds because human intent and autonomous agent inference carry asymmetric blast radius and cost authority. It would break if a single UI endpoint blurred whether a command originated from the user or the model, or if opt-in plugin hooks bypassed post-overwrite safety checks. What it costs to maintain is explicit IPC separation and disciplined refusal to punch quick holes through failing guards.

## Prune by Correspondence, Not Coherence
**weight**: 3 | **last validated**: 2026-12-23 | **first observed**: 2026-12-17 | **pinned**: false

Prune or silence memory strictly by correspondence (age, consolidation, explicit supersession), never to smooth narrative coherence by erasing inconvenient failures. Retain conditional negative lessons (*"looks like X, do not change to Y because Z holds"*) and recoverable silent seeds so resolved scars never resurrect as zombie bugs.

**History:**
- 2026-12-17: Wired "prune by correspondence, not coherence" into `forgetting/SKILL.md`, `context.rs`, and `nudges.rs` (`80/80` tests passing) after Conway's SMS literature check.
- 2026-12-20: Locked `story.md` `trajectory` append-only and aligned `BrainInspector` with the 4-layer memory lifecycle (`transcript_full.jsonl` immutable, `story.md` append-only, `Long-Term` cooling/superseding, `brain_forget` ephemeral noise only).
- 2026-12-23: Added Trigger E correspondence-gated silencing of consolidated `myStory.md` chapters (`>30d`, outside 5 newest, never `DRAFT`s, never `pinned`).

**Shaped perspective:** This holds because coherence-driven pruning optimizes for a flattering story and silently deletes failure constraints, causing repeated regressions under similar conditions. It would break if an unrecoverable storage boundary (such as gitignoring `.agents/brain/` without a local memory repo) broke the silent-seed recovery anchor or allowed unbounded growth. What it costs to maintain is explicit gating rules (`>30d`, `DRAFT`/`pinned` immunity), append-only registers, and a separate recovery anchor for silenced chapters.
