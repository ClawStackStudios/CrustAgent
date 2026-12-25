#!/usr/bin/env python3
"""PreToolUse lifecycle hook:
1. Records pending tool call by stepIdx so PostToolUse can correlate edits & verification commands.
2. Mechanically blocks direct writes into `.git/` metadata.
3. Mechanically blocks full-file Overwrite clobbering of existing append-only brain registers
   (`myStory.md`, `myStory_archive.md`, `decisionsMade.md`, `decision-log.md`, `dreamLog.md`,
   `dreamLearnings.md`, `dreamConsolidation.md`, `dissolved.md`, and `long-term/*.md`).
4. Mechanically blocks accidental secret keys written into `.agents/brain/` files.
5. Escalates destructive shell commands (`rm -rf /`, `git push --force main`, `git reset --hard`)
   to `force_ask` so the user explicitly confirms.
"""
from __future__ import annotations

from pathlib import Path
from typing import Any
from hook_common import (
    DESTRUCTIVE_CMD_PATTERNS,
    find_secrets,
    is_append_only_brain_file,
    is_brain_path,
    is_git_internal_path,
    load_state,
    read_stdin_json,
    safe_conv_id,
    save_state,
    write_stdout_json,
)

WRITE_TOOLS = {"write_to_file", "replace_file_content", "multi_replace_file_content"}


def extract_written_text(args: dict[str, Any]) -> str:
    chunks: list[str] = []
    for key in ("CodeContent", "ReplacementContent"):
        val = args.get(key)
        if isinstance(val, str):
            chunks.append(val)
    rc = args.get("ReplacementChunks")
    if isinstance(rc, list):
        for chunk in rc:
            if isinstance(chunk, dict) and isinstance(chunk.get("ReplacementContent"), str):
                chunks.append(chunk["ReplacementContent"])
    return "\n".join(chunks)


def main() -> None:
    payload = read_stdin_json()
    conv_id = safe_conv_id(payload)
    tool_call = payload.get("toolCall") or {}
    tname = str(tool_call.get("name") or "")
    args = tool_call.get("args") or {}
    step_idx = str(payload.get("stepIdx") if payload.get("stepIdx") is not None else "unknown")

    state = load_state(conv_id)
    state.setdefault("pending_tools", {})[step_idx] = {
        "name": tname,
        "target_file": str(args.get("TargetFile") or ""),
        "command_line": str(args.get("CommandLine") or ""),
    }
    save_state(conv_id, state)

    if tname in WRITE_TOOLS:
        target = str(args.get("TargetFile") or "")
        if target and is_git_internal_path(target):
            write_stdout_json({
                "decision": "deny",
                "reason": (
                    f"Blocked direct write to `{target}` inside `.git/` metadata. "
                    "Mutating `.git/` directly risks repository corruption; use standard `git` commands instead."
                ),
            })
            return

        if (
            tname == "write_to_file"
            and target
            and is_append_only_brain_file(target)
            and bool(args.get("Overwrite"))
            and Path(target).is_file()
            and Path(target).stat().st_size > 0
        ):
            write_stdout_json({
                "decision": "deny",
                "reason": (
                    f"Blocked full-file overwrite of append-only cognitive register `{Path(target).name}`. "
                    "Append or replace targeted blocks (e.g., `DRAFT` consolidation or `> [reconsolidated]` "
                    "annotations) using `replace_file_content` so autobiographical history is preserved."
                ),
            })
            return

        if target and is_brain_path(target):
            written = extract_written_text(args)
            leaked = find_secrets(written)
            if leaked:
                write_stdout_json({
                    "decision": "deny",
                    "reason": (
                        f"Blocked write to brain file `{target}` because it contains potential secret(s): "
                        f"{', '.join(leaked)}. Treat brain registers as public; redact credentials before writing."
                    ),
                })
                return

    if tname == "run_command":
        cmd = str(args.get("CommandLine") or "")
        for label, pat in DESTRUCTIVE_CMD_PATTERNS:
            if pat.search(cmd):
                write_stdout_json({
                    "decision": "force_ask",
                    "reason": (
                        f"Destructive command pattern detected ({label}): `{cmd[:140]}`. "
                        "Explicit confirmation required before proceeding."
                    ),
                })
                return

    write_stdout_json({"decision": "allow"})


if __name__ == "__main__":
    main()
