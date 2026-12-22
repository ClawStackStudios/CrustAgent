use serde::Serialize;

use crate::brain::db::BrainDb;
use crate::brain::types::{ConversationRecord, NudgeCadenceType};
use crate::error::CoreResult;
use crate::loop_engine::context::EphemeralNudge;

pub const TRAIL_CADENCE_TOOLS: i64 = 8;
pub const REFLECT_CADENCE_TOOLS: i64 = 20;
pub const REFLECT_CADENCE_TURNS: i64 = 10;

#[derive(Debug, Clone, Serialize)]
pub struct BuiltinNudgeDescriptor {
    pub key: &'static str,
    pub name: &'static str,
    pub cadence_description: &'static str,
    pub description: &'static str,
}

pub const TASK_PROGRESS_CADENCE_TOOLS: i64 = 4;

pub fn builtin_nudge_descriptors() -> Vec<BuiltinNudgeDescriptor> {
    vec![
        BuiltinNudgeDescriptor {
            key: "builtin:trail",
            name: "Working Trail Update",
            cadence_description: "Every 8 tool calls since last story write",
            description: "Reminds the agent to record verified facts, corrections, and open uncertainties in myStory.md.",
        },
        BuiltinNudgeDescriptor {
            key: "builtin:reflect",
            name: "Periodic Reflection & Metabolism",
            cadence_description: "Every 20 tool calls or 10 turns",
            description: "Prompts the agent to reconcile myStory.md, promote durable habits, and hard-forget stale noise.",
        },
        BuiltinNudgeDescriptor {
            key: "builtin:pre_compaction",
            name: "Pre-Compaction Story Flush",
            cadence_description: "Before every auto or manual compaction",
            description: "Ensures load-bearing state is flushed into the Brain before older turns are summarized.",
        },
        BuiltinNudgeDescriptor {
            key: "builtin:task_progress",
            name: "Proactive Task List Update",
            cadence_description: "Every 4 tool calls while task_list.md has open items",
            description: "Prompts the agent to tick [x]/[/] checkboxes and record verification outcomes in task_list.md.",
        },
    ]
}

fn consecutive_recent_failures(db: &BrainDb, conv_id: &str) -> usize {
    let Ok(runs) = db.list_tool_runs(conv_id) else {
        return 0;
    };
    let mut streak = 0usize;
    for r in runs.iter().rev() {
        let failed = if r.tool_name == "run_command" {
            let exit_code = r
                .result_json
                .as_deref()
                .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                .and_then(|v| v.get("exit_code").and_then(|e| e.as_i64()));
            r.status != "succeeded" || exit_code != Some(0)
        } else {
            r.status == "failed"
        };
        if failed {
            streak += 1;
        } else {
            break;
        }
    }
    streak
}

pub fn select_task_progress_nudge(
    db: &BrainDb,
    paths: &crate::brain::BrainPaths,
    conv: &ConversationRecord,
    supports_tools: bool,
) -> CoreResult<Option<EphemeralNudge>> {
    if !supports_tools {
        return Ok(None);
    }
    let fail_streak = consecutive_recent_failures(db, &conv.id);
    if fail_streak >= 2 {
        let last_friction = db.get_nudge_last_fired(&conv.id, "builtin:friction")?;
        if (conv.tool_call_count - last_friction) >= 2 {
            db.set_nudge_last_fired(&conv.id, "builtin:friction", conv.tool_call_count)?;
            return Ok(Some(EphemeralNudge {
                names: vec!["Friction Reflection".to_string()],
                kind: "builtin".to_string(),
                prompt: format!(
                    "Friction alert ({fail_streak} consecutive failures): stop symptom-patching. Restate Expected vs. Actual, trace the root gap in the code or environment, and verify your assumption before retry #{}.",
                    fail_streak + 1
                ),
            }));
        }
    }
    let ev = crate::loop_engine::task_evidence::inspect_task_evidence(db, paths, &conv.id)?;
    if !ev.has_task_list {
        return Ok(None);
    }
    let last = db.get_nudge_last_fired(&conv.id, "builtin:task_progress")?;
    let due_by_tools = (conv.tool_call_count - last) >= TASK_PROGRESS_CADENCE_TOOLS && ev.done < ev.total;
    let due_by_failure = ev.last_terminal_failed && (conv.tool_call_count - last) >= 1;
    if !due_by_tools && !due_by_failure {
        return Ok(None);
    }
    db.set_nudge_last_fired(&conv.id, "builtin:task_progress", conv.tool_call_count)?;
    let extra = if ev.last_terminal_failed {
        " Your last terminal command failed—note the failure and next fix in `task_list.md`."
    } else {
        ""
    };
    Ok(Some(EphemeralNudge {
        names: vec!["Task List Progress".to_string()],
        kind: "builtin".to_string(),
        prompt: format!(
            "Proactive task check: `task_list.md` is at {}/{} complete. Update checkboxes (`[x]` / `[/]`) and any newly discovered sub-steps via `write_artifact(filename='task_list.md', artifact_kind='task_list', push_to_user=true)` as you work.{extra}",
            ev.done, ev.total
        ),
    }))
}

pub fn pre_compaction_nudge() -> EphemeralNudge {
    EphemeralNudge {
        names: vec!["Pre-Compaction Story Flush".to_string()],
        kind: "builtin".to_string(),
        prompt: "Context compaction is about to run. Before older turns are summarized, review your active work using Brain tools ONLY: update `myStory.md` (`story_append` / `story_reflect`) with verified state, causal turning points, and open uncertainties, promote any durable cross-project preference (`brain_promote`), and hard-delete stale entries (`brain_forget`). Keep this brief.".to_string(),
    }
}

/// Evaluate due built-in + custom nudges using persistent delta triggers (`current - last >= cadence`)
/// with strict subsumption (`reflect > trail`), `step == 0` guard for turn-cadence nudges,
/// and max 1 built-in + 2 custom nudges per step.
pub fn select_due_nudges(
    db: &BrainDb,
    conv: &ConversationRecord,
    step: usize,
    supports_tools: bool,
) -> CoreResult<Option<EphemeralNudge>> {
    let mut parts: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut kind = "custom".to_string();

    // 1. Built-in invariants (only when model supports tools so it can invoke Brain tools)
    if supports_tools {
        let last_reflect_turn = db.get_nudge_last_fired(&conv.id, "builtin:reflect:turns")?;
        let reflect_due_tools =
            (conv.tool_call_count - conv.last_reflect_tool_count) >= REFLECT_CADENCE_TOOLS;
        let reflect_due_turns =
            step == 0 && (conv.turn_count - last_reflect_turn) >= REFLECT_CADENCE_TURNS;

        let last_trail_fired = db.get_nudge_last_fired(&conv.id, "builtin:trail")?;
        let effective_trail_base = conv.last_story_write_tool_count.max(last_trail_fired);
        let trail_delta = conv.tool_call_count - effective_trail_base;
        let trail_threshold = match db.list_tool_runs(&conv.id) {
            Ok(runs) if !runs.is_empty() => {
                let has_mutation = runs.iter().rev().take(TRAIL_CADENCE_TOOLS as usize).any(|r| {
                    matches!(
                        r.tool_name.as_str(),
                        "write_to_file"
                            | "replace_file_content"
                            | "multi_replace_file_content"
                            | "run_command"
                            | "write_artifact"
                    )
                });
                if has_mutation { TRAIL_CADENCE_TOOLS } else { TRAIL_CADENCE_TOOLS * 2 }
            }
            _ => TRAIL_CADENCE_TOOLS,
        };
        let trail_due = trail_delta >= trail_threshold;

        if reflect_due_tools || reflect_due_turns {
            kind = "builtin".to_string();
            names.push("Periodic Reflection".to_string());
            parts.push(
                "Periodic reflection check: call `story_reflect` to reconcile `myStory.md` against verified reality (strip defensive framing, scope rules to conditions like `fails under Y` via partial-truth merge rather than deleting valid kernels, and only revise rules on a concrete prediction mismatch), promote durable habits with `brain_promote`, and hard-delete stale noise with `brain_forget` (prune by correspondence, not coherence).".to_string(),
            );
            db.set_nudge_last_fired(&conv.id, "builtin:reflect:turns", conv.turn_count)?;
            db.set_nudge_last_fired(&conv.id, "builtin:trail", conv.tool_call_count)?;
            let _ = db.increment_conversation_counters(&conv.id, 0, 0, true, true);
        } else if trail_due {
            kind = "builtin".to_string();
            names.push("Working Trail Update".to_string());
            parts.push(
                "Trail check: record a brief causal turning point via `story_append` (`trigger -> action -> consequence`), any prediction error, explicit `self` vs. `[user]` attribution, and—if you deviated from the plan or spec—the exact rule set aside and the concrete constraint forcing it so a fresh session can pick up cold.".to_string(),
            );
            db.set_nudge_last_fired(&conv.id, "builtin:trail", conv.tool_call_count)?;
        }
    }

    // 2. Custom user nudges (workspace-scoped prioritized over global; max 2 per step)
    let mut custom = db.list_custom_nudges(Some(&conv.workspace_id))?;
    custom.sort_by_key(|n| n.workspace_id.is_none());

    let mut custom_added = 0usize;
    for nudge in custom.into_iter().filter(|n| n.enabled) {
        if custom_added >= 2 {
            break;
        }
        let key = format!("custom:{}", nudge.id);
        let last = db.get_nudge_last_fired(&conv.id, &key)?;
        let (due, current_val) = match nudge.cadence_type {
            NudgeCadenceType::Turns => (
                step == 0 && conv.turn_count > 0 && (conv.turn_count - last) >= nudge.cadence_value,
                conv.turn_count,
            ),
            NudgeCadenceType::ToolCalls => (
                conv.tool_call_count > 0 && (conv.tool_call_count - last) >= nudge.cadence_value,
                conv.tool_call_count,
            ),
        };
        if due {
            names.push(nudge.name.clone());
            parts.push(format!("[Custom Nudge — {}]: {}", nudge.name, nudge.prompt));
            db.set_nudge_last_fired(&conv.id, &key, current_val)?;
            custom_added += 1;
        }
    }

    if parts.is_empty() {
        return Ok(None);
    }

    Ok(Some(EphemeralNudge {
        names,
        kind,
        prompt: parts.join("\n\n"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delta_triggering_handles_multi_tool_jumps_and_subsumes_trail_under_reflect() {
        let db = BrainDb::open_in_memory().unwrap();
        let ws = db.add_or_get_workspace("W", "/tmp/w", None, false).unwrap();
        let conv = db.create_conversation(&ws.id, "C", None).unwrap();

        // Jump from 0 -> 9 tool calls in one batch (passes cadence 8 without modulo skip)
        let conv = db
            .increment_conversation_counters(&conv.id, 1, 9, false, false)
            .unwrap();
        let n1 = select_due_nudges(&db, &conv, 1, true).unwrap().unwrap();
        assert_eq!(n1.names, vec!["Working Trail Update"]);

        // Immediate next step at count 9 should NOT spam again
        assert!(select_due_nudges(&db, &conv, 2, true).unwrap().is_none());

        // Jump to 21 tool calls -> Reflect fires and subsumes Trail
        let conv = db
            .increment_conversation_counters(&conv.id, 0, 12, false, false)
            .unwrap();
        let n2 = select_due_nudges(&db, &conv, 1, true).unwrap().unwrap();
        assert_eq!(n2.names, vec!["Periodic Reflection"]);
    }

    #[test]
    fn turn_cadence_custom_nudge_fires_only_at_step_zero() {
        let db = BrainDb::open_in_memory().unwrap();
        let ws = db.add_or_get_workspace("W", "/tmp/w", None, false).unwrap();
        let conv = db.create_conversation(&ws.id, "C", None).unwrap();
        db.upsert_custom_nudge(
            None,
            Some(&ws.id),
            "Check Tests",
            "Verify unit tests pass",
            NudgeCadenceType::Turns,
            2,
            true,
        )
        .unwrap();

        let conv = db
            .increment_conversation_counters(&conv.id, 2, 0, false, false)
            .unwrap();
        // step=1 must NOT fire turn-cadence nudge
        assert!(select_due_nudges(&db, &conv, 1, true).unwrap().is_none());
        // step=0 fires cleanly
        let fired = select_due_nudges(&db, &conv, 0, true).unwrap().unwrap();
        assert_eq!(fired.names, vec!["Check Tests"]);
    }
}
