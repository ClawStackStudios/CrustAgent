#!/usr/bin/env python3
"""Shared utilities, per-conversation state, secret patterns, cognitive memory probes,
and workspace probes for the proactive-dev-ksd executable plugin. Stdlib-only.
"""
from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

from code_metrics import (
    LOC_HARD_CEILING,
    LOC_SOFT_WARN,
    MAX_NESTING_DEPTH,
    count_file_lines,
    measure_max_nesting,
)

STATE_ROOT = Path("/tmp/proactive-dev-ksd")
BRAIN_BLOAT_BYTES = 60_000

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

APPEND_ONLY_BRAIN_FILES = {
    "myStory.md",
    "myStory_archive.md",
    "decisionsMade.md",
    "decision-log.md",
    "dreamLog.md",
    "dreamLearnings.md",
    "dreamConsolidation.md",
    "dissolved.md",
}

CODE_EXTENSIONS = {
    ".rs", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs",
    ".py", ".go", ".kt", ".kts", ".java", ".swift", ".c",
    ".cc", ".cpp", ".h", ".hpp", ".cs", ".rb", ".php", ".sh",
}

VERIFY_CMD_RE = re.compile(
    r"\b(cargo\s+(test|check|clippy|build)|npm\s+(test|run\s+(test|build|lint|check|typecheck))"
    r"|pnpm\s+(test|build|lint)|yarn\s+(test|build|lint)|vitest|jest|pytest|unittest"
    r"|tsc\b|eslint|ruff|mypy|go\s+(test|build|vet)|gradle|gradlew|ksd_audit\.py|test_plugin\.py)\b",
    re.IGNORECASE,
)

SECRET_PATTERNS = [
    ("Private Key Block", re.compile(r"-----BEGIN (?:RSA |EC |DSA |OPENSSH )?PRIVATE KEY-----")),
    ("GitHub Token", re.compile(r"\bgh[pousr]_[A-Za-z0-9]{30,}\b")),
    ("OpenAI/API Secret Key", re.compile(r"\bsk-[A-Za-z0-9]{20,}\b")),
    ("AWS Access Key ID", re.compile(r"\bAKIA[0-9A-Z]{16}\b")),
    ("Live hu- Token", re.compile(r"\bhu-[A-Za-z0-9_-]{16,}\b")),
]

DESTRUCTIVE_CMD_PATTERNS = [
    ("Recursive root delete", re.compile(r"\brm\s+-[a-zA-Z]*r[a-zA-Z]*f[a-zA-Z]*\s+/(?:\s|$)")),
    ("Force push to protected branch", re.compile(r"\bgit\s+push\b.*(?:--force|-f)\b.*\b(main|master)\b")),
    ("Hard git reset", re.compile(r"\bgit\s+reset\s+--hard\b")),
]

DRAFT_HEADING_RE = re.compile(r"^##\s+\[\d{4}-\d{2}-\d{2}\]\s+[—-]\s+DRAFT\b", re.MULTILINE)
WOVEN_DONE_RE = re.compile(r"\bwoven:\s*(true|n/a)\b", re.IGNORECASE)
WOVEN_PARKED_RE = re.compile(r"\bwoven:\s*parked\b", re.IGNORECASE)
DISSOLVED_SEED_RE = re.compile(r"^\s*git:\s*[0-9a-f]{6,40}\b", re.MULTILINE | re.IGNORECASE)


def read_stdin_json() -> dict[str, Any]:
    """Read JSON payload from stdin; return empty dict on malformed/empty input."""
    try:
        raw = sys.stdin.read()
        if not raw.strip():
            return {}
        data = json.loads(raw)
        return data if isinstance(data, dict) else {}
    except Exception:
        return {}


def write_stdout_json(payload: dict[str, Any]) -> None:
    """Emit compact JSON to stdout."""
    sys.stdout.write(json.dumps(payload, ensure_ascii=False) + "\n")
    sys.stdout.flush()


def safe_conv_id(payload: dict[str, Any]) -> str:
    raw = str(payload.get("conversationId") or "default")
    cleaned = re.sub(r"[^A-Za-z0-9_.-]", "_", raw)
    return cleaned[:96] or "default"


def primary_workspace(payload: dict[str, Any]) -> Path | None:
    paths = payload.get("workspacePaths")
    if isinstance(paths, list) and paths:
        p = Path(str(paths[0]))
        if p.exists():
            return p
    return None


def state_path(conv_id: str) -> Path:
    STATE_ROOT.mkdir(parents=True, exist_ok=True)
    return STATE_ROOT / f"{conv_id}.json"


def load_state(conv_id: str) -> dict[str, Any]:
    path = state_path(conv_id)
    default: dict[str, Any] = {
        "boot_injected": False,
        "pending_tools": {},
        "unverified_code_files": [],
        "pending_loc_alerts": [],
        "pending_nesting_alerts": [],
        "consecutive_cmd_failures": 0,
        "friction_alert_pending": False,
        "stop_strikes": 0,
        "edits_since_story_touch": 0,
        "story_nudge_sent": False,
    }
    if not path.exists():
        return default
    try:
        loaded = json.loads(path.read_text(encoding="utf-8"))
        if isinstance(loaded, dict):
            default.update(loaded)
    except Exception:
        pass
    return default


def save_state(conv_id: str, state: dict[str, Any]) -> None:
    try:
        path = state_path(conv_id)
        pt = state.get("pending_tools")
        if isinstance(pt, dict) and len(pt) > 40:
            keys = sorted(pt.keys())[-20:]
            state["pending_tools"] = {k: pt[k] for k in keys}
        tmp = path.with_suffix(".tmp")
        tmp.write_text(json.dumps(state, indent=2), encoding="utf-8")
        tmp.replace(path)
    except Exception:
        pass


def is_code_file(file_path: str) -> bool:
    return Path(file_path).suffix.lower() in CODE_EXTENSIONS


def is_brain_path(file_path: str) -> bool:
    norm = file_path.replace("\\", "/")
    return (
        "/.agents/brain/" in norm
        or Path(norm).name in APPEND_ONLY_BRAIN_FILES
        or norm.endswith("/story.md")
    )


def is_append_only_brain_file(file_path: str) -> bool:
    norm = file_path.replace("\\", "/")
    if "/.agents/brain/long-term/" in norm and norm.endswith(".md"):
        return True
    return "/.agents/brain/" in norm and Path(norm).name in APPEND_ONLY_BRAIN_FILES


def is_git_internal_path(file_path: str) -> bool:
    norm = file_path.replace("\\", "/")
    return "/.git/" in norm or norm.startswith(".git/") or norm.endswith("/.git")


def find_secrets(text: str) -> list[str]:
    if not text:
        return []
    return [label for label, pat in SECRET_PATTERNS if pat.search(text)]


def run_git_probe(workspace: Path, args: list[str], timeout: float = 2.0) -> str | None:
    try:
        res = subprocess.run(
            ["git", *args],
            cwd=str(workspace),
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


def check_brain_contract(workspace: Path) -> list[str]:
    """Check for case-drift filenames or rogue `.agents/brain/dreams/` directory."""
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
