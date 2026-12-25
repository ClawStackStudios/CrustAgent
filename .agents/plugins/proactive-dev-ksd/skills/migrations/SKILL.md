---
name: migrations
description: Bootstrap the 12-file Core Brain Contract or migrate a legacy .agents/memory-bank/ directory into the canonical .agents/brain/ architecture.
---

<migrate-to-brain>
Bootstrap a fresh repo's `.agents/brain/` layout or migrate a legacy `.agents/memory-bank/` directory to the canonical 12-file Core Brain Contract defined in [`BRAIN_SOP.md`](../memory-handoff-molt/references/BRAIN_SOP.md).

## Mode A — Bootstrap a Fresh Repo (Idempotent)
Run the bundled deterministic scaffolder (never overwrites existing files):
```bash
python3 ../../scripts/brain_init.py --workspace <repo_path> --dry-run
python3 ../../scripts/brain_init.py --workspace <repo_path>
```
This creates the exact 8 root cognitive registers (`.agents/brain/{activeContext,myStory,myStory_archive,decisionsMade,dreamLog,dreamLearnings,dreamConsolidation,dissolved}.md`), 4 cortical LTM registers (`.agents/brain/long-term/{patterns,decisions,learnings,constraints}.md`), initializes `.agents/brain/.git` with an initial baseline commit, and ensures `.agents/brain/` is ignored in the project's `.gitignore` so brain history versions independently from project code.

## Mode B — Migrate Legacy `.agents/memory-bank/` → `.agents/brain/`
### Prerequisites
1. Clean git worktree (`git status --porcelain` empty). If dirty, halt and ask the user to commit or stash first.
2. `.agents/memory-bank/` exists and `.agents/brain/` does not yet exist.

### Steps
1. **Rename the root directory:**
   ```bash
   git mv .agents/memory-bank .agents/brain
   ```
2. **Scaffold any missing canonical 12-file registers** (preserves all migrated files untouched):
   ```bash
   python3 ../../scripts/brain_init.py --workspace .
   ```
3. **Update stale `.agents/memory-bank` textual references:**
   ```bash
   find .agents/ -type f -name "*.md" -exec sed -i 's|\.agents/memory-bank|.agents/brain|g' {} +
   ```
4. **Verify with `ksd_audit.py`:**
   ```bash
   python3 ../../scripts/ksd_audit.py --workspace .
   ```
5. **Commit cleanly** after user approval.
</migrate-to-brain>
