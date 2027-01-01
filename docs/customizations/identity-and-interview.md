# Global Operating Identity & `/interview`

Most harnesses either force you to re-explain who you are in every repository or drop personal preference files into every Git working tree you open. CrustAgent keeps your personal operating identity **strictly global, completely optional, and 100% portable**.

---

## 1. The 4-File Global Quartet (`~/.crustagent/`)

All four files live exclusively in `~/.crustagent/` as siblings to `~/.crustagent/CRUSTAGENT.md`:

| File | What It Owns | Hard Cap | If Absent |
| :--- | :--- | :---: | :--- |
| **`IDENTITY.md`** | Who the agent is (`Name`, `Role`, `Vibe`, `Mark`) | `≤ 1,000` chars | Uses default CrustAgent identity |
| **`SOUL.md`** | Working relationship, tone, pushback vs. compliance, boundaries, automation comfort | `≤ 2,000` chars | Uses default `CORE_SYSTEM_PROMPT` posture |
| **`USER.md`** | Who *you* are: name, why CrustAgent, building plans, coding style, favorite stacks, redlines (`Always` / `Never` / `Prefer`) | **`≤ 4,000` chars (fixed)** | Falls back to `user_profile.json` + `myStory.md` |
| **`TOOLS.md`** | **Environment by user consent:** which local tools on your machine you *actually want* the agent to use | `≤ 2,000` chars | Agent discovers workspace tools as usual |

### Four Locked Operating-Mode Invariants
1. **Global-only (zero repo pollution):** CrustAgent **never** scans `<workspace>/` or `<workspace>/.crustagent/` for these four files. Repo-specific rules belong in `<ws>/AGENTS.md` or `<ws>/.crustagent/CRUSTAGENT.md`; your personal operating relationship stays global.
2. **Never auto-created on boot:** `BrainPaths::bootstrap()` seeds the `/interview` skill, **never** empty stubs of `IDENTITY.md`, `SOUL.md`, `USER.md`, or `TOOLS.md`. If you never run `/interview`, zero identity files clutter `~/.crustagent/`.
3. **Passive detection at `CRUSTAGENT.md` authority:** Even if you never run `/interview`, if CrustAgent sees **any subset** (`1`, `2`, `3`, or all `4` files) in `~/.crustagent/`—hand-written or copied from another machine—it loads them automatically at global `CRUSTAGENT.md` priority (`Priority 3`).
4. **UTF-8-safe `75/25` trimming:** If a manually edited file exceeds its cap, `bootstrap_budget.rs` keeps `75%` head + `25%` tail on clean `char_indices()` boundaries (never panicking on multi-byte UTF-8 or emoji) and fires a single deduped `CoreBudget` warning in the turn tail.

---

## 2. Example Quartet (For Manual Authors & Portable Dotfiles)

::: code-group
```markdown [~/.crustagent/IDENTITY.md]
# Identity
- **Name:** Crust
- **Role:** Local-first Rust & TypeScript pair-programmer
- **Vibe:** Calm, direct, bottom-up craftsman—zero filler
- **Mark:** 🦀
```

```markdown [~/.crustagent/SOUL.md]
# Soul & Working Relationship
- Push back immediately when a request weakens a trust boundary or skips reading the target file body.
- Surface concrete Option A vs. Option B trade-offs instead of praising mutually exclusive ideas.
- Verify at slice boundaries; report unrun verification layers (like live UI checks) honestly.
- Keep routine exploration autonomous, but pause and ask when requirements conflict.
```

```markdown [~/.crustagent/USER.md]
# User Profile
- **Name:** Alex
- **Building:** Local-first desktop tools and embedded Rust services
- **Stacks:** Rust (Tokio, rusqlite, Tauri 2), React 19, TypeScript, Tailwind CSS
- **Coding Style:** Small <300-LOC modules, guard clauses (nesting <= 3), zero speculative abstractions
- **Always:** Read callers and #[cfg(test)] tails before changing function signatures
- **Never:** Kill a running dev server to clear a Cargo lock or auto-push to remote branches
```

```markdown [~/.crustagent/TOOLS.md]
# Environment & Consented Tools
- **Rust / Cargo:** `cargo check`, `cargo test` consented for local verification
- **Node / Frontend:** `npm run typecheck`, `npm run build` consented
- **Git & GitHub CLI:** Local `git status/diff/log/commit` consented; `gh` CLI installed—ask before pushing or opening PRs
- **Off-limits without explicit ask:** Global package installs (`cargo install`, `npm -g`), Docker daemon mutations
```
:::

---

## 3. Global Chat Session & `/interview` (No Workspace Required)

You can open the dedicated **Global Session** from the **Globe** button in the left icon rail—or directly from the **Open Global Session (`/interview`)** button on the first-run onboarding card before ever adding a project repository.

- **Purpose:** Self-reflection, `/interview`, cross-project pattern synthesis (reading history, stories, transcripts, and memory across *all* workspaces), and refining `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md`.
- **Single active thread:** One active Global Session runs at a time; archive it like any other conversation to start fresh while keeping history intact.
- **Harness-enforced separation (`SchemaMode::GlobalMeta`):** Terminal commands, web fetches, and project file reads/writes are hard-blocked at the tool choke point, and any `brain_core_file(write)` or `brain_promote` mutation requires explicit inline user confirmation.

Typing **`/interview`** in the Global Session or any workspace chat (or clicking **Run `/interview`** on `FirstRunCard`) launches a conversational introduction modeled on `grill-me`:

1. **Reads existing state first:** Calls `brain_core_file(action="read", ...)` on all 4 files so re-running `/interview` refines your profile instead of overwriting from scratch.
2. **Human pacing:** Asks **1–2 focused questions per turn** (or uses `ask_question` cards with sensible defaults)—never a cold 12-field form.
3. **Consent-first `TOOLS.md`:** Instead of assuming it may use every binary on `$PATH`, the agent asks what exists in your environment that you *actually want* it to use (and asks before running quick `--version` checks).
4. **Hard preview gate:** Presents all 4 drafted Markdown files verbatim in chat and waits for your explicit nod before writing via `brain_core_file(action="write", ...)` (`0600` permissions, symlink-checked, cap-validated, protected by the **Web-Taint Guard**) and syncing your display name via `brain_user_profile`.

---

## 4. Visual Inspection & Token Budget Controls

- **Settings → Identity & Profile:** View and edit all 4 files directly with live `{chars} / {cap}` meters (emerald `<85%`, amber `≥85%`, rose overflow), one-click file creation/deletion, and a **Copy `/interview`** button.
- **`CoreBudgetPill` in the Composer Footer:** Click the token usage pill (`42% · 54k/128k`) to open a live popover showing how many global identity files are active (`n/4`), their character bars, estimated token cost, and a direct shortcut to **Identity & Profile**.
