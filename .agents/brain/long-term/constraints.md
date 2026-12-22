# Long-Term Constraints

> Ratified invariants and security boundaries (weight >= 3). Append-only history; `pinned: true` entries are immune to decay.

## Trust Boundary Separates Human Authority From Agent Autonomy
**weight**: 5 | **last validated**: 2026-12-20 | **first observed**: 2026-12-16 | **pinned**: false

Keep agent execution gated, isolated by default, and `$0`-safe while giving direct human actions clean bypass channels. Never solve user friction or hook failures by weakening agent safety walls.

**History:**
- 2026-12-16: Added dedicated `run_user_terminal_command` IPC bypassing agent gates (keeping env scrubbing/redaction) instead of loosening `Secure` mode.
- 2026-12-16: Left verified `CenterPane.tsx` edits unstaged rather than bypassing a broken `PreToolUse` hook script.
- 2026-12-19: Preserved `Spec 2 §3` plugin-hook isolation by default behind explicit `allow_hooks` opt-in and immutable `System` hooks.
- 2026-12-19: Defaulted async background-task wakeups to next-turn tail injection (`$0` surprise spend), auto-waking only inside active `/goal`.
- 2026-12-20: Pushed back against reviving a retired legacy Cline reflection rule to protect single-source registers and approval gates.

**Shaped perspective:** This holds because human intent and autonomous agent inference carry asymmetric blast radius and cost authority. It would break if a single UI endpoint blurred whether a command originated from the user or the model, or if opt-in plugin hooks bypassed post-overwrite safety checks. What it costs to maintain is explicit IPC separation and disciplined refusal to punch quick holes through failing guards.
