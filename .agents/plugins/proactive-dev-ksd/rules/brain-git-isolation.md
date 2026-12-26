# Dual Git Repos — Brain vs. Project Isolation (`proactive-dev-ksd`)

Workspaces using this plugin operate with **two separate, nested Git repositories**. Never confuse them or cross their boundaries:

| Repository | Root Path | Tracks | Git Command Prefix |
| :--- | :--- | :--- | :--- |
| **Project Repo** | `.` (workspace root) | Source code, docs, tests, and `.agents/` plugin/rule config | `git ...` |
| **Brain Repo** | `.agents/brain/` *(nested)* | Cognitive memory registers (`activeContext.md`, `myStory.md`, `decisionsMade.md`, `dream*.md`, `dissolved.md`, `long-term/*.md`) | **`git -C .agents/brain ...`** |

## Hard Invariants
1. **Always target `.agents/brain/` with `-C`:** Every brain status, log, branch, commit, diff, or seed recovery (`/forget`, `/remember`) MUST run via `git -C .agents/brain ...`. Plain `git status` or `git log` from `.` inspects the **project** repo, not the brain.
2. **Never commit or force-add `.agents/brain/` into the Project Repo:** `.agents/brain/` must remain listed in the project root `.gitignore` so pushing project code to a remote never leaks private brain history. Never run `git add -f .agents/brain/`.
3. **Independent branch lifecycles:** Dirty files or feature branches in the Project Repo do not block Brain Repo operations (such as `git -C .agents/brain checkout -b chore/forget-pass`), and Brain Repo commits never pollute project commit history.
4. **Bootstrap deterministically:** If `.agents/brain/.git` does not exist yet in a workspace, initialize it cleanly via `python3 .agents/plugins/proactive-dev-ksd/scripts/brain_init.py --workspace .` (idempotent; never overwrites existing files).
