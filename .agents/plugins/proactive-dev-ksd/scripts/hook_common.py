#!/usr/bin/env python3
"""Shared hook I/O, per-conversation state, secret patterns, and path guards
for the proactive-dev-ksd executable plugin. Stdlib-only.
"""
from __future__ import annotations

import json
import re
import sys
import tempfile
from pathlib import Path
from typing import Any

from brain_probe import (
    CORE_BRAIN_ROOT_FILES,
    CORE_LTM_FILES,
    check_brain_contract,
    probe_brain_git,
    probe_cognitive_memory,
    run_git_probe,
)
from code_metrics import (
    LOC_HARD_CEILING,
    LOC_SOFT_WARN,
    MAX_NESTING_DEPTH,
    count_file_lines,
    measure_max_nesting,
)

STATE_ROOT = Path(tempfile.gettempdir()) / "proactive-dev-ksd"
BRAIN_BLOAT_BYTES = 60_000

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
    r"|pnpm\s+(test|build|lint)|yarn\s+(test|build|lint)|bun\s+test|deno\s+test"
    r"|make\s+(test|check|build)|just\s+(test|check|build)|dotnet\s+test|mvn\s+test"
    r"|vitest|jest|pytest|unittest|tsc\b|eslint|ruff|mypy|go\s+(test|build|vet)"
    r"|gradle|gradlew|ksd_audit\.py|test_plugin\.py|test_metrics_and_audit\.py|test_brain_contract\.py)\b",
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
