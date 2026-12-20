#!/usr/bin/env python3
"""PostToolUse lifecycle hook:
Tracks code edits, <300 LOC ceiling crossings, >3 nesting depth violations,
verification command passes, and consecutive command failures to arm
delta-derived PreInvocation & Stop nudges. Always outputs `{}`.
"""
from __future__ import annotations

from pathlib import Path
from hook_common import (
    LOC_HARD_CEILING,
    MAX_NESTING_DEPTH,
    VERIFY_CMD_RE,
    count_file_lines,
    is_brain_path,
    is_code_file,
    load_state,
    measure_max_nesting,
    read_stdin_json,
    safe_conv_id,
    save_state,
    write_stdout_json,
)

WRITE_TOOLS = {"write_to_file", "replace_file_content", "multi_replace_file_content"}


def _record_code_edit(state: dict, target: str) -> None:
    unverified = list(state.get("unverified_code_files") or [])
    if target not in unverified:
        unverified.append(target)
    state["unverified_code_files"] = unverified[-30:]
    state["stop_strikes"] = 0
    state["edits_since_story_touch"] = int(state.get("edits_since_story_touch") or 0) + 1

    short_name = Path(target).name
    lines = count_file_lines(target)
    if lines is not None and lines > LOC_HARD_CEILING:
        alerts = list(state.get("pending_loc_alerts") or [])
        if not any(a.get("path") == short_name for a in alerts):
            alerts.append({"path": short_name, "lines": lines})
        state["pending_loc_alerts"] = alerts[-10:]

    depth, lineno = measure_max_nesting(target)
    if depth > MAX_NESTING_DEPTH:
        nalerts = list(state.get("pending_nesting_alerts") or [])
        if not any(a.get("path") == short_name for a in nalerts):
            nalerts.append({"path": short_name, "depth": depth, "line": lineno})
        state["pending_nesting_alerts"] = nalerts[-10:]


def _record_command_result(state: dict, cmd: str, err: str) -> None:
    if err:
        fails = int(state.get("consecutive_cmd_failures") or 0) + 1
        state["consecutive_cmd_failures"] = fails
        state["friction_alert_pending"] = fails >= 2
        return
    state["consecutive_cmd_failures"] = 0
    state["friction_alert_pending"] = False
    if VERIFY_CMD_RE.search(cmd):
        state["unverified_code_files"] = []
        state["stop_strikes"] = 0


def main() -> None:
    payload = read_stdin_json()
    conv_id = safe_conv_id(payload)
    step_idx = str(payload.get("stepIdx") if payload.get("stepIdx") is not None else "unknown")
    err = str(payload.get("error") or "").strip()

    state = load_state(conv_id)
    pending = state.get("pending_tools") or {}
    meta = pending.pop(step_idx, None)
    if not isinstance(meta, dict):
        tc = payload.get("toolCall") or {}
        args = tc.get("args") or {}
        meta = {
            "name": str(tc.get("name") or ""),
            "target_file": str(args.get("TargetFile") or ""),
            "command_line": str(args.get("CommandLine") or ""),
        }

    tname = meta.get("name", "")
    target = meta.get("target_file", "")
    cmd = meta.get("command_line", "")

    if tname in WRITE_TOOLS and not err and target:
        if is_brain_path(target):
            state["edits_since_story_touch"] = 0
            state["story_nudge_sent"] = False
        elif is_code_file(target):
            _record_code_edit(state, target)
    elif tname == "run_command":
        _record_command_result(state, cmd, err)

    state["pending_tools"] = pending
    save_state(conv_id, state)
    write_stdout_json({})


if __name__ == "__main__":
    main()
