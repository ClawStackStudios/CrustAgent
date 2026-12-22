use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::brain::transcript::{append_transcript_step, TranscriptStepType, TranscriptToolCall};
use crate::error::{CoreError, CoreResult};
use crate::events::HarnessEvent;
use crate::tools::ToolContext;

const MAX_STEPS: usize = 12;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Pending,
    InProgress,
    Done,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepItem {
    pub title: String,
    pub status: StepStatus,
}

pub fn parse_steps(args: &Value) -> CoreResult<Vec<StepItem>> {
    let arr = args
        .get("steps")
        .and_then(Value::as_array)
        .ok_or_else(|| CoreError::Validation("missing required 'steps' array".into()))?;
    if arr.is_empty() || arr.len() > MAX_STEPS {
        return Err(CoreError::Validation(format!(
            "'steps' must contain 1..={MAX_STEPS} items"
        )));
    }
    let mut out = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let parsed: StepItem = serde_json::from_value(item.clone())
            .map_err(|e| CoreError::Validation(format!("invalid step {idx}: {e}")))?;
        if parsed.title.trim().is_empty() {
            return Err(CoreError::Validation(format!(
                "step {idx} title must not be empty"
            )));
        }
        out.push(StepItem {
            title: parsed.title.trim().to_string(),
            status: parsed.status,
        });
    }
    Ok(out)
}

pub fn exec_update_steps(ctx: &ToolContext<'_>, args: &Value) -> CoreResult<Value> {
    let steps = parse_steps(args)?;
    let done = steps
        .iter()
        .filter(|s| matches!(s.status, StepStatus::Done | StepStatus::Skipped))
        .count();
    let total = steps.len();
    let _ = append_transcript_step(
        ctx.paths,
        ctx.redactor,
        ctx.conversation_id,
        TranscriptStepType::ToolCall,
        &format!("update_steps ({done}/{total})"),
        None,
        vec![TranscriptToolCall {
            id: ctx.tool_run_id.to_string(),
            name: "update_steps".to_string(),
            args: json!({ "steps": steps }),
            result: Some(format!("{done}/{total} done")),
        }],
        "complete",
    );
    ctx.event_sink.emit(HarnessEvent::StepsUpdated {
        conversation_id: ctx.conversation_id.to_string(),
        turn_id: ctx.turn_id.to_string(),
        seq: (ctx.next_seq)(),
        steps: steps.clone(),
    });
    Ok(json!({
        "ok": true,
        "done": done,
        "total": total,
        "steps": steps,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_step_bounds_and_statuses() {
        assert!(parse_steps(&json!({ "steps": [] })).is_err());
        let ok = parse_steps(&json!({
            "steps": [
                { "title": "Inspect code", "status": "done" },
                { "title": "Apply edit", "status": "in_progress" },
                { "title": "Verify build", "status": "pending" }
            ]
        }))
        .unwrap();
        assert_eq!(ok.len(), 3);
        assert_eq!(ok[0].status, StepStatus::Done);
        assert_eq!(ok[1].status, StepStatus::InProgress);
    }
}
