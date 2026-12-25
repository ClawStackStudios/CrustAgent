#!/usr/bin/env python3
"""Idempotent deterministic scaffolder for the 12-file Invariable Brain Contract.
Creates missing `.agents/brain/` root registers (8) and `.agents/brain/long-term/`
registers (4) with canonical headers. Never overwrites existing files.

Usage:
  python3 brain_init.py --workspace /path/to/repo [--dry-run] [--json]
"""
from __future__ import annotations

import argparse
import json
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
        "Full originals live in Git history via commit hash. NEVER auto-load; retrieve on explicit cue only.\n"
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


def init_brain(workspace: Path, dry_run: bool = False) -> dict[str, Any]:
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

    return {
        "workspace": str(workspace),
        "dry_run": dry_run,
        "total_contract_files": len(BRAIN_TEMPLATES),
        "created": created,
        "skipped_existing": skipped,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description="Idempotently scaffold the 12-file Core Brain Contract.")
    parser.add_argument("--workspace", default=".", help="Workspace root path")
    parser.add_argument("--dry-run", action="store_true", help="Report files that would be created without writing")
    parser.add_argument("--json", action="store_true", help="Emit JSON output")
    args = parser.parse_args()

    ws = Path(args.workspace).resolve()
    if not ws.is_dir():
        sys.stderr.write(f"Workspace not found: {ws}\n")
        sys.exit(2)

    result = init_brain(ws, dry_run=args.dry_run)
    if args.json:
        print(json.dumps(result, indent=2))
        return

    mode = "DRY-RUN" if args.dry_run else "INITIALIZED"
    print(f"[Brain Init | {mode}] {ws.name}: {len(result['created'])} created, {len(result['skipped_existing'])} existing.")
    for item in result["created"]:
        print(f"  + {item}")


if __name__ == "__main__":
    main()
