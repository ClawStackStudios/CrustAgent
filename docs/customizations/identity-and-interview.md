# Global Operating Identity & `/interview`

Most harnesses either force you to re-explain who you are in every repository or pollute your Git repos with personal preference files. CrustAgent keeps your personal operating identity **strictly global, completely optional, and 100% portable**.

---

## 1. The 4-File Global Quartet (`~/.crustagent/`)

All four files live exclusively in `~/.crustagent/` right alongside `~/.crustagent/CRUSTAGENT.md`:

| File | What It Owns | Character Cap | If Absent |
| :--- | :--- | :---: | :--- |
| **`IDENTITY.md`** | Who the agent is (`Name`, `Role`, `Vibe`, `Mark`) | `≤ 1,000` chars | Uses default CrustAgent identity |
| **`SOUL.md`** | Relationship dynamic, tone, pushback vs. compliance, boundaries, automation comfort | `≤ 2,000` chars | Uses default `CORE_SYSTEM_PROMPT` |
| **`USER.md`** | Who *you* are: name, why CrustAgent, building plans, coding style, favorite stacks, redlines (`Always` / `Never` / `Prefer`) | **`≤ 4,000` chars (fixed)** | Falls back to `user_profile.json` + `myStory.md` |
| **`TOOLS.md`** | **Environment by user consent:** which local tools you *actually want* the agent to use (`git`/`gh`, `node`/`npm`, `cargo`, `python`, build/packaging tools) | `≤ 2,000` chars | Agent discovers workspace tools as usual |

### Locked Operating-Mode Invariants
1. **Global-only:** CrustAgent **never** scans `<workspace>/` or `<workspace>/.crustagent/` for these four files. They define your operating relationship across all projects.
2. **Never auto-created on boot:** `BrainPaths::bootstrap()` seeds the `/interview` skill, **never** empty stubs of `IDENTITY.md`, `SOUL.md`, `USER.md`, or `TOOLS.md`.
3. **Passive detection at `CRUSTAGENT.md` level:** Even if you never run `/interview`, if CrustAgent sees **any subset** (1, 2, 3, or all 4) in `~/.crustagent/`—whether hand-authored or copied from another machine—it loads them automatically at global `CRUSTAGENT.md` authority level.
4. **UTF-8-safe `75/25` trimming:** If a hand-edited file exceeds its cap, `bootstrap_budget.rs` trims the middle cleanly on `char_indices()` boundaries (safe with emoji like `🦀`) and emits a single deduped `CoreBudget` warning in the turn tail.

---

## 2. Initializing Naturally With `/interview`

Typing `/interview` (or clicking **Run `/interview`** on the optional `FirstRunCard`) runs a warm, human-paced introduction modeled on `grill-me`:

1. **Reads what's already there:** Calls `brain_core_file(action="read", ...)` first so it builds on any existing hand-written or copied files.
2. **Natural pacing:** Asks **1–2 branching questions per turn** (with gentle suggested defaults) rather than dumping a 10-question survey.
3. **Environment by consent (`TOOLS.md`):** Asks which tools on your machine you *want* the agent to use—and only runs quick read-only version checks with your nod.
4. **Hard preview gate:** Drafts all 4 Markdown files in chat and waits for your explicit approval before calling `brain_core_file(action="write", ...)` (`0600` perms) and syncing your name via `brain_user_profile(action="set", ...)`.

---

## 3. Managing Manually & Moving Between Machines

- Open **Settings → Identity & Profile** to inspect all 4 files with live `{count} / {max}` character bars (emerald `<85%`, amber `≥85%`, rose overflow), create/edit/delete files manually, or click **Copy `/interview`**.
- Click the **`CoreBudgetPill`** in the chat composer footer to see active global files (`n/4`) and estimated token cost without leaving your conversation.
- **Portability:** Copying `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md` to another CrustAgent installation activates your exact operating relationship immediately on the next turn.
