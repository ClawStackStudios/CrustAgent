#!/usr/bin/env python3
"""Cognitive memory, 12-file Brain Contract, and standalone Brain Git repo probes
for the proactive-dev-ksd plugin. Stdlib-only.
"""
from __future__ import annotations

import re
import subprocess
from pathlib import Path
from typing import Any

CORE_BRAIN_ROOT_FILES = (
    "activeContext.md",
    "myStory.md",
    "myStory_archive.md",
    "decisionsMade.md",
    "dreamLog.md",
    "dreamLearnings.md",
    "dreamConsolidation.md",
    "dissolved.md",
)

CORE_LTM_FILES = (
    "patterns.md",
    "decisions.md",
    "learnings.md",
    "constraints.md",
)

DRAFT_HEADING_RE = re.compile(r"^##\s+\[?\d{4}-\d{2}-\d{2}\]?\s+[—-]\s+DRAFT\b", re.MULTILINE)
WOVEN_DONE_RE = re.compile(r"\bwoven:\s*(true|n/a)\b", re.IGNORECASE)
WOVEN_PARKED_RE = re.compile(r"\bwoven:\s*parked\b", re.IGNORECASE)
DISSOLVED_SEED_RE = re.compile(r"^\s*git:\s*[0-9a-f]{6,40}\b", re.MULTILINE | re.IGNORECASE)


def run_git_probe(repo_dir: Path, args: list[str], timeout: float = 2.0) -> str | None:
    try:
        res = subprocess.run(
            ["git", *args],
            cwd=str(repo_dir),
            capture_output=True,
            text=True,
            timeout=timeout,
        )
        if res.returncode == 0:
            return res.stdout.strip()
    except Exception:
        pass
    return None


def _read_text_safe(path: Path) -> str:
    if not path.is_file():
        return ""
    try:
        return path.read_text(encoding="utf-8", errors="replace")
    except Exception:
        return ""


def probe_brain_git(workspace: Path) -> dict[str, Any]:
    """Inspect whether `.agents/brain/` is a self-contained local Git repo."""
    brain = workspace / ".agents" / "brain"
    info: dict[str, Any] = {
        "initialized": False,
        "branch": None,
        "head": None,
        "dirty_count": 0,
        "tracked_by_parent": False,
    }
    if not brain.is_dir():
        return info

    if (brain / ".git").exists():
        info["initialized"] = True
        info["branch"] = run_git_probe(brain, ["rev-parse", "--abbrev-ref", "HEAD"])
        info["head"] = run_git_probe(brain, ["rev-parse", "--short", "HEAD"])
        porcelain = run_git_probe(brain, ["status", "--porcelain"]) or ""
        info["dirty_count"] = len([ln for ln in porcelain.splitlines() if ln.strip()])

    if (workspace / ".git").exists():
        tracked = run_git_probe(workspace, ["ls-files", ".agents/brain"])
        info["tracked_by_parent"] = bool(tracked)

    return info


def check_brain_contract(workspace: Path) -> list[str]:
    """Check for case-drift filenames, rogue `.agents/brain/dreams/`, or parent-repo brain leak."""
    brain = workspace / ".agents" / "brain"
    if not brain.is_dir():
        return []
    issues: list[str] = []
    if (brain / "dreams").is_dir():
        issues.append("CONTRACT: rogue `.agents/brain/dreams/` dir found (dream*.md belongs in `.agents/brain/` root).")

    expected_root = {f.lower(): f for f in CORE_BRAIN_ROOT_FILES}
    for entry in sorted(brain.iterdir()):
        if entry.is_file() and entry.name.lower() in expected_root and entry.name != expected_root[entry.name.lower()]:
            issues.append(f"CONTRACT: `.agents/brain/{entry.name}` has wrong casing (expected `{expected_root[entry.name.lower()]}`).")

    ltm = brain / "long-term"
    if ltm.is_dir():
        expected_ltm = {f.lower(): f for f in CORE_LTM_FILES}
        for entry in sorted(ltm.iterdir()):
            if entry.is_file() and entry.name.lower() in expected_ltm and entry.name != expected_ltm[entry.name.lower()]:
                issues.append(f"CONTRACT: `.agents/brain/long-term/{entry.name}` has wrong casing (expected `{expected_ltm[entry.name.lower()]}`).")

    bgit = probe_brain_git(workspace)
    if bgit["tracked_by_parent"]:
        issues.append("DUAL-GIT: `.agents/brain/` is tracked by the parent project repo (add `.agents/brain/` to `.gitignore` and untrack with `git rm -r --cached .agents/brain`).")
    return issues


def probe_cognitive_memory(workspace: Path) -> dict[str, Any]:
    """Inspect 4-pillar cognitive memory readiness WITHOUT loading silent engram content."""
    brain = workspace / ".agents" / "brain"
    info: dict[str, Any] = {
        "brain_exists": brain.is_dir(),
        "story_bytes": 0,
        "unconsolidated_drafts": 0,
        "unwoven_dream_learnings": 0,
        "parked_dream_learnings": 0,
        "dissolved_seeds": 0,
        "has_active_context": False,
        "has_decisions_made": False,
        "has_long_term": False,
        "ltm_count": 0,
        "missing_ltm": [],
        "brain_git": probe_brain_git(workspace),
        "subagents": [],
    }
    if not brain.is_dir():
        return info

    story = brain / "myStory.md"
    if story.is_file():
        info["story_bytes"] = story.stat().st_size
        info["unconsolidated_drafts"] = len(DRAFT_HEADING_RE.findall(_read_text_safe(story)))

    dl_txt = _read_text_safe(brain / "dreamLearnings.md")
    for sec in re.split(r"(?m)^##\s+", dl_txt)[1:]:
        if WOVEN_PARKED_RE.search(sec):
            info["parked_dream_learnings"] += 1
        elif not WOVEN_DONE_RE.search(sec):
            info["unwoven_dream_learnings"] += 1

    dissolved_txt = _read_text_safe(brain / "dissolved.md")
    info["dissolved_seeds"] = len(DISSOLVED_SEED_RE.findall(dissolved_txt))

    info["has_active_context"] = (brain / "activeContext.md").is_file()
    info["has_decisions_made"] = (brain / "decisionsMade.md").is_file()
    ltm_dir = brain / "long-term"
    info["has_long_term"] = ltm_dir.is_dir()
    if ltm_dir.is_dir():
        missing = [f for f in CORE_LTM_FILES if not (ltm_dir / f).is_file()]
        info["ltm_count"] = len(CORE_LTM_FILES) - len(missing)
        info["missing_ltm"] = missing

    ws_agents = workspace / ".agents" / "agents"
    bundled_agents = Path(__file__).resolve().parent.parent / "agents"
    for name in ("dreamer", "forgetter"):
        if (ws_agents / name / "agent.md").is_file() or (bundled_agents / name / "agent.md").is_file():
            info["subagents"].append(name)

    return info
