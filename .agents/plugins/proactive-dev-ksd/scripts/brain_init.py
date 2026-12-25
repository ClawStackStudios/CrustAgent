#!/usr/bin/env python3
"""Idempotent deterministic scaffolder for the 12-file Invariable Brain Contract
and its self-contained local Git repository (`.agents/brain/.git`).

Creates missing `.agents/brain/` root registers (8) and `.agents/brain/long-term/`
registers (4) with canonical headers, initializes `.agents/brain/` as its own local
Git repo (making an initial baseline commit if empty), and adds `.agents/brain/` to
the project's `.gitignore` so brain history stays isolated from the project repo.
Never overwrites existing files.

Usage:
  python3 brain_init.py --workspace /path/to/repo [--dry-run] [--no-git] [--json]
"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path
from typing import Any

BRAIN_TEMPLATES: dict[str, str] = {
    "activeContext.md": (
        "# Active Context\n\n"
        "> Working memory (~3–4 integrated chunks + prospective priming from `/wake`). "
        "Evict finished or superseded items before encoding replacements.\n\n"
        "## Current Focus\n\n"
        "## Prospective Priming\n"
    ),
    "myStory.md": (
        "# My Story\n\n"
        "> First-person autobiographical narrative (`\"I\"` is strictly the agent). "
        "Drafts are marked `DRAFT`, consolidated entries replace them (raw drafts archived), "
        "and reconsolidation annotations append only.\n"
    ),
    "myStory_archive.md": (
        "# Story Archive\n\n"
        "> Read-only pre-consolidation hippocampal `DRAFT` archive. Never edited.\n"
    ),
    "decisionsMade.md": (
        "# Decisions Made\n\n"
        "> Append-only auditable companion capturing context, source, options, choice, "
        "felt reason, valence, and confidence.\n"
    ),
    "dreamLog.md": (
        "# Dream Log\n\n"
        "> Associative narrative stream from offline `/dream` passes (*smoke*). Append-only.\n"
    ),
    "dreamLearnings.md": (
        "# Dream Learnings\n\n"
        "> Crystallized invariants, high-salience seeds, and resolved tensions from `/dream` "
        "(*fire*). Integrated into `activeContext.md` by `/wake`.\n"
    ),
    "dreamConsolidation.md": (
        "# Dream Consolidation\n\n"
        "> Promotion gate tracking, decay scans, and merge/supersede logs from `/dream`. Append-only.\n"
    ),
    "dissolved.md": (
        "# Dissolved\n\n"
        "> Compressed silent-engram index of released temporal entries (`Latent → Silent`). "
        "Full originals live in `.agents/brain/` Git history via commit hash. "
        "NEVER auto-load; retrieve on explicit cue only.\n"
    ),
    "long-term/patterns.md": (
        "# Ratified System Patterns\n\n"
        "> Crystallized architectural and workflow invariants proven across ≥3 independent contexts. "
        "Exclusive writer: `/dream` (post-approval). Never delete; re-scope or supersede.\n"
    ),
    "long-term/decisions.md": (
        "# Durable Decision Framings\n\n"
        "> Shaped framings of why X beat Y and what makes the choice legible. "
        "Exclusive writer: `/dream` (post-approval). Never delete; re-scope or supersede.\n"
    ),
    "long-term/learnings.md": (
        "# Earned Learnings\n\n"
        "> Multi-cycle engineering sensitivities and earned heuristics (not raw facts). "
        "Exclusive writer: `/dream` (post-approval). Never delete; re-scope or supersede.\n"
    ),
    "long-term/constraints.md": (
        "# Constraint History\n\n"
        "> Boundary history — what broke when violated and why the wall stays up. "
        "Exclusive writer: `/dream` (post-approval). Never delete; re-scope or supersede.\n"
    ),
}


def _git(cwd: Path, args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(["git", *args], cwd=str(cwd), capture_output=True, text=True, timeout=10)


def _ensure_parent_gitignore(workspace: Path, dry_run: bool) -> bool:
    """Ensure `.agents/brain/` is ignored in the project's `.gitignore`."""
    gi = workspace / ".gitignore"
    existing = gi.read_text(encoding="utf-8", errors="replace") if gi.is_file() else ""
    if any(ln.strip() in (".agents/brain/", ".agents/brain") for ln in existing.splitlines()):
        return False
    if dry_run:
        return True
    prefix = "" if (not existing or existing.endswith("\n")) else "\n"
    gi.write_text(
        existing + prefix + "\n# Local agent brain (self-contained Git repo)\n.agents/brain/\n",
        encoding="utf-8",
    )
    return True


def _ensure_brain_git_repo(brain_root: Path, dry_run: bool) -> dict[str, Any]:
    """Initialize `.agents/brain/` as a standalone local Git repo with a baseline commit."""
    has_git = (brain_root / ".git").exists()
    if dry_run:
        return {"git_initialized": not has_git, "baseline_committed": not has_git}

    brain_root.mkdir(parents=True, exist_ok=True)
    initialized_now = False
    if not has_git:
        res = _git(brain_root, ["init", "-b", "main"])
        if res.returncode != 0:
            _git(brain_root, ["init"])
        initialized_now = True

    has_head = _git(brain_root, ["rev-parse", "--verify", "HEAD"]).returncode == 0
    baseline_committed = False
    if not has_head:
        _git(brain_root, ["add", "-A"])
        commit = _git(brain_root, [
            "-c", "user.name=Brain Init",
            "-c", "user.email=brain@local",
            "commit", "-m", "chore(brain): initial baseline snapshot",
        ])
        baseline_committed = commit.returncode == 0

    return {"git_initialized": initialized_now, "baseline_committed": baseline_committed}


def init_brain(workspace: Path, dry_run: bool = False, with_git: bool = True) -> dict[str, Any]:
    brain_root = workspace / ".agents" / "brain"
    created: list[str] = []
    skipped: list[str] = []

    for rel, content in BRAIN_TEMPLATES.items():
        target = brain_root / rel
        if target.exists():
            skipped.append(f".agents/brain/{rel}")
            continue
        created.append(f".agents/brain/{rel}")
        if not dry_run:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content, encoding="utf-8")

    gitignore_updated = _ensure_parent_gitignore(workspace, dry_run=dry_run) if with_git else False
    git_state = _ensure_brain_git_repo(brain_root, dry_run=dry_run) if with_git else {
        "git_initialized": False, "baseline_committed": False,
    }

    return {
        "workspace": str(workspace),
        "dry_run": dry_run,
        "total_contract_files": len(BRAIN_TEMPLATES),
        "created": created,
        "skipped_existing": skipped,
        "gitignore_updated": gitignore_updated,
        **git_state,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description="Idempotently scaffold the 12-file Core Brain & local Git repo.")
    parser.add_argument("--workspace", default=".", help="Workspace root path")
    parser.add_argument("--dry-run", action="store_true", help="Report actions without writing")
    parser.add_argument("--no-git", action="store_true", help="Skip initializing .agents/brain/.git and .gitignore")
    parser.add_argument("--json", action="store_true", help="Emit JSON output")
    args = parser.parse_args()

    ws = Path(args.workspace).resolve()
    if not ws.is_dir():
        sys.stderr.write(f"Workspace not found: {ws}\n")
        sys.exit(2)

    result = init_brain(ws, dry_run=args.dry_run, with_git=not args.no_git)
    if args.json:
        print(json.dumps(result, indent=2))
        return

    mode = "DRY-RUN" if args.dry_run else "INITIALIZED"
    print(f"[Brain Init | {mode}] {ws.name}: {len(result['created'])} created, {len(result['skipped_existing'])} existing.")
    for item in result["created"]:
        print(f"  + {item}")
    if result["git_initialized"]:
        print("  + .agents/brain/.git (standalone local brain repo)")
    if result["gitignore_updated"]:
        print("  + .gitignore (.agents/brain/ ignored from project repo)")


if __name__ == "__main__":
    main()
