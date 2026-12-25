#!/usr/bin/env python3
"""Executable KSD Workspace Audit CLI (`ksd_audit.py`).
Checks:
1. Module LOC ceiling (< 300 lines — separate concerns if larger; 250 advisory)
2. Control-flow nesting ceiling (max 3 deep — flatten with guard clauses/helpers)
3. Epistemic uncertainty & intentional debt markers (`// TODO(uncertainty)`, `// shortcut:`)
4. 4-Pillar Cognitive Memory health & brain secret leak scan
5. Git drift snapshot (branch, HEAD, dirty file count)
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
from pathlib import Path
from typing import Any

from hook_common import (
    BRAIN_BLOAT_BYTES,
    CODE_EXTENSIONS,
    LOC_HARD_CEILING,
    LOC_SOFT_WARN,
    MAX_NESTING_DEPTH,
    check_brain_contract,
    find_secrets,
    measure_max_nesting,
    probe_cognitive_memory,
    run_git_probe,
)

SKIP_DIRS = {
    ".git", "node_modules", "target", "dist", "build", ".next",
    ".venv", "venv", "__pycache__", ".gradle", ".idea", "vendor",
}
UNCERTAINTY_RE = re.compile(r"^\s*(?://|#)\s*(?:TODO\(uncertainty\)|shortcut:)", re.IGNORECASE)


def _scan_code_file(fpath: Path, rel: str, acc: dict[str, Any]) -> None:
    try:
        lines = fpath.read_text(encoding="utf-8", errors="replace").splitlines()
    except Exception:
        return
    n = len(lines)
    acc["scanned"] += 1
    acc["max_loc"] = max(acc["max_loc"], n)
    if n > LOC_HARD_CEILING:
        acc["loc_over_300"].append({"file": rel, "lines": n})
    elif n > LOC_SOFT_WARN:
        acc["loc_warn_250"].append({"file": rel, "lines": n})

    depth, lineno = measure_max_nesting(fpath)
    acc["max_nesting"] = max(acc["max_nesting"], depth)
    if depth > MAX_NESTING_DEPTH:
        acc["nesting_over_3"].append({"file": rel, "depth": depth, "line": lineno})

    for idx, line in enumerate(lines, 1):
        if UNCERTAINTY_RE.search(line):
            acc["markers"].append({"file": rel, "line": idx, "text": line.strip()[:120]})


def _scan_brain_hygiene(workspace: Path) -> list[str]:
    findings: list[str] = check_brain_contract(workspace)
    brain_dir = workspace / ".agents" / "brain"
    if not brain_dir.is_dir():
        return findings
    for bfile in sorted(brain_dir.rglob("*.md")):
        rel = str(bfile.relative_to(workspace))
        if bfile.name == "myStory.md" and bfile.stat().st_size > BRAIN_BLOAT_BYTES:
            findings.append(
                f"BLOAT: `{rel}` is {bfile.stat().st_size // 1024} KB (> 60 KB; run `/dream` consolidation)."
            )
        try:
            txt = bfile.read_text(encoding="utf-8", errors="replace")
        except Exception:
            continue
        leaked = find_secrets(txt)
        if leaked:
            findings.append(f"SECRET: `{rel}` matched {', '.join(leaked)} — scrub immediately.")
    return findings


def audit_workspace(workspace: Path) -> dict[str, Any]:
    acc: dict[str, Any] = {
        "scanned": 0,
        "max_loc": 0,
        "max_nesting": 0,
        "loc_over_300": [],
        "loc_warn_250": [],
        "nesting_over_3": [],
        "markers": [],
    }
    for root, dirs, files in os.walk(workspace):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
        for fname in files:
            fpath = Path(root) / fname
            if fpath.suffix.lower() in CODE_EXTENSIONS:
                _scan_code_file(fpath, str(fpath.relative_to(workspace)), acc)

    branch = run_git_probe(workspace, ["rev-parse", "--abbrev-ref", "HEAD"])
    head = run_git_probe(workspace, ["rev-parse", "--short", "HEAD"])
    porcelain = run_git_probe(workspace, ["status", "--porcelain"]) or ""
    dirty_files = [ln for ln in porcelain.splitlines() if ln.strip()]

    return {
        "workspace": str(workspace),
        "git": {"branch": branch, "head": head, "dirty_count": len(dirty_files)},
        "scanned_code_files": acc["scanned"],
        "max_loc": acc["max_loc"],
        "max_nesting": acc["max_nesting"],
        "loc_over_300": sorted(acc["loc_over_300"], key=lambda x: -x["lines"]),
        "loc_warn_250": sorted(acc["loc_warn_250"], key=lambda x: -x["lines"]),
        "nesting_over_3": sorted(acc["nesting_over_3"], key=lambda x: -x["depth"]),
        "uncertainty_and_shortcut_markers": acc["markers"],
        "cognitive_memory": probe_cognitive_memory(workspace),
        "brain_findings": _scan_brain_hygiene(workspace),
    }


def render_markdown(report: dict[str, Any]) -> str:
    g, c = report["git"], report["cognitive_memory"]
    lines = [
        f"# KSD Workspace Audit — `{Path(report['workspace']).name}`",
        f"- **Git:** `{g['branch']}` @ `{g['head']}` ({g['dirty_count']} dirty files)",
        f"- **Code Files Scanned:** {report['scanned_code_files']} | **Max LOC:** {report['max_loc']} (ceiling: {LOC_HARD_CEILING}) | **Max Nesting:** {report['max_nesting']} (max: {MAX_NESTING_DEPTH})",
        f"- **LOC > 300 Violations:** {len(report['loc_over_300'])} | **251–300 Advisory:** {len(report['loc_warn_250'])} | **Nesting > 3 Violations:** {len(report['nesting_over_3'])}",
        f"- **Epistemic/Shortcut Markers:** {len(report['uncertainty_and_shortcut_markers'])} | **Brain Hygiene Findings:** {len(report['brain_findings'])}",
    ]
    if c["brain_exists"]:
        subagents = ", ".join(c["subagents"]) if c["subagents"] else "none"
        bg = c.get("brain_git") or {}
        if bg.get("initialized"):
            bg_str = f"`{bg.get('branch')}` @ `{bg.get('head')}` ({bg.get('dirty_count', 0)} dirty)"
        else:
            bg_str = "uninitialized"
        lines.append(
            f"- **Brain Git Repo:** {bg_str} | **Parent-Tracked Leak:** {bool(bg.get('tracked_by_parent'))}"
        )
        lines.append(
            f"- **4-Pillar Memory Orbit:** {c['unconsolidated_drafts']} `DRAFT`(s) | "
            f"{c['unwoven_dream_learnings']} unwoven / {c['parked_dream_learnings']} parked learnings | "
            f"{c['dissolved_seeds']} silent seed(s) | `long-term/`: {c['ltm_count']}/4 | isolated subagents: {subagents}"
        )
    if report["loc_over_300"]:
        lines.append("\n## Files Over 300 LOC Ceiling (Separate Concerns)")
        lines.extend(f"- `{item['file']}` — **{item['lines']}** lines" for item in report["loc_over_300"][:20])
    if report["nesting_over_3"]:
        lines.append("\n## Files Over Max Nesting Depth 3 (Flatten)")
        lines.extend(
            f"- `{item['file']}:{item['line']}` — depth **{item['depth']}**"
            for item in report["nesting_over_3"][:20]
        )
    if report["uncertainty_and_shortcut_markers"]:
        lines.append("\n## Open `TODO(uncertainty)` / `shortcut:` Markers")
        lines.extend(f"- `{m['file']}:{m['line']}` — `{m['text']}`" for m in report["uncertainty_and_shortcut_markers"][:20])
    if report["brain_findings"]:
        lines.append("\n## Brain Hygiene Findings")
        lines.extend(f"- {bf}" for bf in report["brain_findings"])
    return "\n".join(lines)


def main() -> None:
    parser = argparse.ArgumentParser(description="Run KSD workspace audit.")
    parser.add_argument("--workspace", default=".", help="Workspace root path")
    parser.add_argument("--json", action="store_true", help="Emit JSON output")
    parser.add_argument("--strict", action="store_true", help="Exit 1 on >300 LOC, >3 nesting, or brain secrets")
    args = parser.parse_args()

    ws = Path(args.workspace).resolve()
    if not ws.is_dir():
        sys.stderr.write(f"Workspace not found: {ws}\n")
        sys.exit(2)

    report = audit_workspace(ws)
    print(json.dumps(report, indent=2) if args.json else render_markdown(report))

    if args.strict:
        has_secret = any(f.startswith("SECRET:") for f in report["brain_findings"])
        if report["loc_over_300"] or report["nesting_over_3"] or has_secret:
            sys.exit(1)


if __name__ == "__main__":
    main()
