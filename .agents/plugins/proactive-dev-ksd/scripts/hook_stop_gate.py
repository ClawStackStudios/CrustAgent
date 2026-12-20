#!/usr/bin/env python3
"""Stop lifecycle hook (loop-safe post-edit verification gate):
- Light Gear (no code files mutated): returns `{}` immediately (0 ceremony).
- Craft Gear (code files mutated without a passing test/build/check command):
  fires AT MOST ONCE (`stop_strikes < 1`) per edit batch on clean `model_stop`
  when `fullyIdle` is true, nudging the agent to verify destination state and
  run the 5-Axis Edge-Case Self-Audit—or honestly report why verification cannot run.
"""
from __future__ import annotations

from pathlib import Path
from hook_common import (
    load_state,
    read_stdin_json,
    safe_conv_id,
    save_state,
    write_stdout_json,
)

MAX_STOP_STRIKES = 1


def main() -> None:
    payload = read_stdin_json()
    conv_id = safe_conv_id(payload)
    term_reason = str(payload.get("terminationReason") or "model_stop")
    fully_idle = payload.get("fullyIdle", True)

    if term_reason != "model_stop" or fully_idle is False:
        write_stdout_json({})
        return

    state = load_state(conv_id)
    unverified = list(state.get("unverified_code_files") or [])
    strikes = int(state.get("stop_strikes") or 0)

    if not unverified or strikes >= MAX_STOP_STRIKES:
        write_stdout_json({})
        return

    state["stop_strikes"] = strikes + 1
    save_state(conv_id, state)

    sample = ", ".join(f"`{Path(p).name}`" for p in unverified[:6])
    extra = f" (+{len(unverified) - 6} more)" if len(unverified) > 6 else ""

    write_stdout_json({
        "decision": "continue",
        "reason": (
            f"Unverified code edits detected ({sample}{extra}) with no passing test, build, "
            "or audit command since the last edit. Before finishing: (1) run the project's "
            "test/build/live check (or `ksd_audit.py`) to verify destination state, and "
            "(2) hold the diff up to the light via `post-work-reflection` (care & pride, no shortcuts "
            "or fake fallbacks) + quick 5-Axis Edge-Case check. If no runner exists in this "
            "environment, report the unverified surface honestly and conclude."
        ),
    })


if __name__ == "__main__":
    main()
