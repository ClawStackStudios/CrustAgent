#!/usr/bin/env python3
"""PreInvocation lifecycle hook:
1. Cold-boot situational brief (invocationNum <= 1): git branch/HEAD/dirty count,
   root AGENTS.md, 4-pillar cognitive memory readiness (unconsolidated DRAFTs,
   unwoven/parked dreamLearnings, silent dissolved seed count without auto-loading
   its content, activeContext/long-term, dreamer/forgetter availability), and active stage.
2. Delta-derived nudges on later turns (0 spam when clean):
   - Consecutive command failure friction reflection (>= 2 failures)
   - Module LOC > 300 ceiling & > 3 nesting depth alerts
   - Gentle trail heartbeat after >= 4 code edits without touching story
"""
from __future__ import annotations

from pathlib import Path
from hook_common import (
    BRAIN_BLOAT_BYTES,
    load_state,
    primary_workspace,
    probe_cognitive_memory,
    read_stdin_json,
    run_git_probe,
    safe_conv_id,
    save_state,
    write_stdout_json,
)


def build_cold_boot_brief(workspace: Path) -> str:
    parts: list[str] = [f"[KSD Cold-Boot Brief | {workspace.name}]"]

    branch = run_git_probe(workspace, ["rev-parse", "--abbrev-ref", "HEAD"])
    head = run_git_probe(workspace, ["rev-parse", "--short", "HEAD"])
    porcelain = run_git_probe(workspace, ["status", "--porcelain"])
    if branch and head:
        dirty_lines = [ln for ln in (porcelain or "").splitlines() if ln.strip()]
        dirty_str = f"{len(dirty_lines)} dirty" if dirty_lines else "clean"
        parts.append(f"Git: `{branch}` @ `{head}` ({dirty_str}).")

    anchors: list[str] = []
    if (workspace / "AGENTS.md").is_file():
        anchors.append("root `AGENTS.md`")

    cog = probe_cognitive_memory(workspace)
    if cog["brain_exists"]:
        bgit = cog.get("brain_git") or {}
        if bgit.get("initialized") and bgit.get("branch") and bgit.get("head"):
            bdirty = f"{bgit['dirty_count']} dirty" if bgit.get("dirty_count") else "clean"
            parts.append(f"Brain Git: `{bgit['branch']}` @ `{bgit['head']}` ({bdirty}).")
        elif cog["brain_exists"]:
            parts.append("Brain Git: uninitialized (run `brain_init.py` to version `.agents/brain/` separately).")
        if bgit.get("tracked_by_parent"):
            parts.append("Warning: `.agents/brain/` is tracked by parent project repo.")
        if cog["story_bytes"] > 0:
            kb = cog["story_bytes"] // 1024
            if cog["story_bytes"] > BRAIN_BLOAT_BYTES:
                anchors.append(f"`.agents/brain/myStory.md` ({kb} KB — consider `/dream` consolidation)")
            else:
                anchors.append(f"`.agents/brain/myStory.md` ({kb} KB)")
        if cog["has_decisions_made"]:
            anchors.append("`decisionsMade.md`")
        if cog["has_active_context"]:
            anchors.append("`activeContext.md`")
        if cog["has_long_term"]:
            anchors.append(f"`long-term/` ({cog['ltm_count']}/4)")

    stages_dir = workspace / ".agents" / "skills" / "project" / "stages"
    if stages_dir.is_dir():
        stage_dirs = sorted(p.name for p in stages_dir.iterdir() if p.is_dir())
        if stage_dirs:
            anchors.append(f"active stage `{stage_dirs[0]}`")

    if anchors:
        parts.append("Anchors: " + ", ".join(anchors) + ".")

    cog_signals: list[str] = []
    if cog["unconsolidated_drafts"] > 0:
        cog_signals.append(f"{cog['unconsolidated_drafts']} unconsolidated DRAFT(s) -> `/dream` ready")
    if cog["unwoven_dream_learnings"] > 0:
        cog_signals.append(f"{cog['unwoven_dream_learnings']} unwoven dream learning(s) -> `/wake` ready")
    if cog["parked_dream_learnings"] > 0:
        cog_signals.append(f"{cog['parked_dream_learnings']} parked learning(s) awaiting corroboration")
    if cog["dissolved_seeds"] > 0:
        cog_signals.append(f"{cog['dissolved_seeds']} silent seed(s) in `dissolved.md` (cue-only)")
    if cog["subagents"]:
        cog_signals.append("isolated subagents: " + "/".join(cog["subagents"]))

    if cog_signals:
        parts.append("Memory Orbit: " + "; ".join(cog_signals) + ".")

    parts.append(
        "Proactive posture: Match gear (0 rungs Light Q&A/1-line; 3 rungs `pre-work-assumptions` single-phase; "
        "19 rungs `craft-loop-19-rung` >1 phase — slice into phases, never monolith sweeps), "
        "read actual bodies before cutting, spot-check brain claims against live code, and verify destination state."
    )
    return " ".join(parts)


def main() -> None:
    payload = read_stdin_json()
    conv_id = safe_conv_id(payload)
    state = load_state(conv_id)
    inv_num = int(payload.get("invocationNum") or 1)
    workspace = primary_workspace(payload)

    messages: list[str] = []

    if (inv_num <= 1 or not state.get("boot_injected")) and workspace is not None:
        messages.append(build_cold_boot_brief(workspace))
        state["boot_injected"] = True

    if state.get("friction_alert_pending"):
        fails = int(state.get("consecutive_cmd_failures") or 2)
        messages.append(
            f"[KSD Friction Reflection] {fails} consecutive command failures detected. "
            "Pause before running another command: restate Expected vs. Actual output, "
            "trace the root gap instead of patching the symptom, and seal any hard-won scar."
        )
        state["friction_alert_pending"] = False

    loc_alerts = state.get("pending_loc_alerts") or []
    if loc_alerts:
        formatted = ", ".join(f"`{item['path']}` ({item['lines']}L)" for item in loc_alerts[:5])
        messages.append(
            f"[KSD Modularity Alert] File(s) crossed the 300-line ceiling: {formatted}. "
            "Separate concerns into focused modules before adding more logic."
        )
        state["pending_loc_alerts"] = []

    nesting_alerts = state.get("pending_nesting_alerts") or []
    if nesting_alerts:
        formatted = ", ".join(
            f"`{item['path']}:{item['line']}` (depth {item['depth']})" for item in nesting_alerts[:5]
        )
        messages.append(
            f"[KSD Nesting Alert] File(s) exceeded max nesting depth 3: {formatted}. "
            "Flatten with early returns, guard clauses, or extracted helpers."
        )
        state["pending_nesting_alerts"] = []

    if int(state.get("edits_since_story_touch") or 0) >= 4 and not state.get("story_nudge_sent"):
        if workspace is not None and (workspace / ".agents" / "brain").is_dir():
            messages.append(
                "[KSD Trail Heartbeat] 4+ code edits landed since last `.agents/brain/` touch. "
                "When this stroke settles, record source-monitored choices and open uncertainties via `/story`."
            )
            state["story_nudge_sent"] = True

    save_state(conv_id, state)

    if messages:
        write_stdout_json({
            "injectSteps": [{"ephemeralMessage": "\n".join(messages)}]
        })
    else:
        write_stdout_json({})


if __name__ == "__main__":
    main()
