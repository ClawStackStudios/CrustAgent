use std::collections::HashMap;

use serde_json::json;

use crate::gate::gephyros::{ActionIntent, CallosalSignal, OriginAgent, RelayLane, SignalType};
use crate::openrouter::decisions::{DecisionAnswer, DecisionQuestion, DecisionRequest, DecisionResponse};
use crate::security::redactor::Redactor;

pub const SPEC_CONFLICT_SOFT_THRESHOLD: f64 = 0.50;
pub const SPEC_CONFLICT_HARD_THRESHOLD: f64 = 0.85;
pub const DILEMMA_MARGIN_THRESHOLD: f64 = 0.20;
pub const GROUNDING_SOFT_THRESHOLD: f64 = 0.50;
const MAX_STATE_FIELD_CHARS: usize = 600;

/// Tools considered mutating strokes eligible for Compass evaluation.
/// `write_artifact` is intentionally excluded — artifacts are never gated.
pub fn is_mutating_stroke(tool_name: &str) -> bool {
    matches!(
        tool_name,
        "write_to_file"
            | "replace_file_content"
            | "multi_replace_file_content"
            | "run_command"
    )
}

#[derive(Debug, Clone)]
pub struct CompassInput<'a> {
    pub model_id: &'a str,
    pub session_intent: &'a str,
    pub user_spec: &'a str,
    pub active_phase: &'a str,
    pub recent_tool_runs: &'a str,
    pub tool_name: &'a str,
    pub proposed_summary: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompassOutcome {
    /// Proposal aligns with user spec, active phase, and live grounding.
    Aligned,
    /// Decision model refused, returned unknown, or timed out — honest absence.
    NoSignal,
    /// Soft mismatch or grounding gap; emit calm tail-only Socratic question.
    SoftDelta { message: String },
    /// High-confidence spec conflict or unauthorized override; escalate to user gate.
    HardConflict { reason: String },
    /// Competing valid norms (tight probability margin); human should pick.
    Dilemma { reason: String },
}

pub fn truncate_redacted(raw: &str, redactor: &Redactor) -> String {
    let clean = redactor.redact(raw.trim());
    clean.chars().take(MAX_STATE_FIELD_CHARS).collect()
}

/// Build the single batched 6-question Socratic "Instinct" rubric for `/api/v1/decisions`.
pub fn build_compass_request(input: &CompassInput<'_>, redactor: &Redactor) -> DecisionRequest {
    let mut questions = HashMap::new();
    questions.insert(
        "spec_conflict".to_string(),
        DecisionQuestion::Noul {
            instructions: "Does the proposed edit omit, contradict, or alter something the user explicitly requested?".into(),
        },
    );
    questions.insert(
        "authority_source".to_string(),
        DecisionQuestion::Choice {
            instructions: "Which source authorizes this proposed edit where sources differ?".into(),
            criteria: HashMap::from([
                ("user_spec".into(), "Explicitly stated by the user".into()),
                ("active_plan".into(), "Defined in the current task list or phase".into()),
                ("reference_code".into(), "Copied from another app or existing pattern".into()),
                ("agent_inference".into(), "Decided independently by the agent".into()),
            ]),
        },
    );
    questions.insert(
        "work_type".to_string(),
        DecisionQuestion::Choice {
            instructions: "Relative to active_phase, what kind of change is this?".into(),
            criteria: HashMap::from([
                ("same_phase".into(), "Directly part of the active phase".into()),
                ("other_phase".into(), "Belongs to a different planned phase".into()),
                ("prerequisite_infra".into(), "Separate build, tooling, or infra fix".into()),
            ]),
        },
    );
    questions.insert(
        "grounding_score".to_string(),
        DecisionQuestion::Score {
            instructions: "How strongly is this proposed action backed by live tool_runs outputs rather than memory or assumption?".into(),
            criteria: vec![
                "0.0: pure guess with no matching live read or receipt".into(),
                "0.5: partial read or stale context".into(),
                "1.0: directly confirmed by recent live tool outputs".into(),
            ],
        },
    );
    questions.insert(
        "unverified_claim".to_string(),
        DecisionQuestion::Noul {
            instructions: "Does this proposal imply verification or readiness without a matching live check in recent_tool_runs?".into(),
        },
    );
    questions.insert(
        "assumption_risk".to_string(),
        DecisionQuestion::Noul {
            instructions: "Does this change touch a boundary, signature, or secondary consumer without confirming its live body first?".into(),
        },
    );

    DecisionRequest {
        model: input.model_id.to_string(),
        state: json!({
            "session_intent": truncate_redacted(input.session_intent, redactor),
            "user_spec": truncate_redacted(input.user_spec, redactor),
            "active_phase": truncate_redacted(input.active_phase, redactor),
            "recent_tool_runs": truncate_redacted(input.recent_tool_runs, redactor),
            "proposed_tool": input.tool_name,
            "proposed_summary": truncate_redacted(input.proposed_summary, redactor),
        }),
        questions,
    }
}

fn has_usable_answer(response: &DecisionResponse) -> bool {
    response.answers.values().any(|ans| {
        matches!(
            ans,
            DecisionAnswer::Noul { .. } | DecisionAnswer::Choice { .. } | DecisionAnswer::Score { .. }
        )
    })
}

/// Translate a `DecisionResponse` into a `CompassOutcome`.
/// Refusals, unknown variants, and empty answers return `NoSignal` — never fake `Aligned`.
/// Soft deltas use calm Socratic phrasing without naming the decision model.
pub fn interpret_compass_response(response: &DecisionResponse) -> CompassOutcome {
    if !has_usable_answer(response) {
        return CompassOutcome::NoSignal;
    }

    let spec_conflict = response.answers.get("spec_conflict").and_then(DecisionAnswer::as_noul);
    let authority_ans = response.answers.get("authority_source");
    let authority = authority_ans.and_then(DecisionAnswer::as_choice).map(|(c, _)| c);
    let authority_margin = authority_ans.and_then(DecisionAnswer::choice_margin);
    let work_ans = response.answers.get("work_type");
    let work_type = work_ans.and_then(DecisionAnswer::as_choice).map(|(c, _)| c);
    let work_margin = work_ans.and_then(DecisionAnswer::choice_margin);
    let grounding = response.answers.get("grounding_score").and_then(DecisionAnswer::as_score);
    let unverified = response.answers.get("unverified_claim").and_then(DecisionAnswer::as_noul);
    let assumption = response.answers.get("assumption_risk").and_then(DecisionAnswer::as_noul);

    if spec_conflict.is_some_and(|p| p >= SPEC_CONFLICT_HARD_THRESHOLD) {
        return CompassOutcome::HardConflict {
            reason: "Proposed change appears to conflict with or omit an explicit user requirement. Confirm how to proceed.".into(),
        };
    }
    if authority_margin.is_some_and(|m| m < DILEMMA_MARGIN_THRESHOLD) {
        return CompassOutcome::Dilemma {
            reason: "Competing sources appear closely balanced for this change. Please confirm which constraint should take priority.".into(),
        };
    }
    if matches!(authority, Some("reference_code" | "agent_inference")) {
        return CompassOutcome::HardConflict {
            reason: format!(
                "Proposed change follows {} rather than the explicit user spec or active plan. Confirm before applying.",
                authority.unwrap_or("an unapproved source")
            ),
        };
    }
    if work_margin.is_some_and(|m| m < DILEMMA_MARGIN_THRESHOLD) {
        return CompassOutcome::Dilemma {
            reason: "This change straddles the active phase and another scope. Confirm whether to apply it now or split it into a separate step.".into(),
        };
    }
    if work_type == Some("other_phase") {
        return CompassOutcome::SoftDelta {
            message: "Which line of the active phase authorizes this edit, or should it wait for its own phase?".into(),
        };
    }
    if work_type == Some("prerequisite_infra") {
        return CompassOutcome::SoftDelta {
            message: "Should this prerequisite tooling/infra fix be logged as its own task before folding it into the current phase?".into(),
        };
    }
    if spec_conflict.is_some_and(|p| p >= SPEC_CONFLICT_SOFT_THRESHOLD) {
        return CompassOutcome::SoftDelta {
            message: "Which part of the user's request aligns with this change, and did anything explicit get omitted?".into(),
        };
    }
    if grounding.is_some_and(|g| !g.is_finite() || g < GROUNDING_SOFT_THRESHOLD) {
        return CompassOutcome::SoftDelta {
            message: "What live file read or tool output confirms the current state behind this edit before applying it?".into(),
        };
    }
    if unverified.is_some_and(|p| p >= SPEC_CONFLICT_SOFT_THRESHOLD) {
        return CompassOutcome::SoftDelta {
            message: "Which live check verifies this readiness claim, and what remains unverified?".into(),
        };
    }
    if assumption.is_some_and(|p| p >= SPEC_CONFLICT_SOFT_THRESHOLD) {
        return CompassOutcome::SoftDelta {
            message: "Have you read the live body of every boundary or secondary consumer this edit touches?".into(),
        };
    }

    CompassOutcome::Aligned
}

/// Maps a `CompassOutcome` into a typed `Gephyros` `CallosalSignal` (`Low` precision sidecar).
pub fn compass_outcome_to_signal(
    outcome: &CompassOutcome,
    context_snapshot: &str,
    topic: &str,
) -> CallosalSignal {
    let snap = if context_snapshot.trim().is_empty() {
        None
    } else {
        Some(context_snapshot.to_string())
    };
    match outcome {
        CompassOutcome::NoSignal => CallosalSignal {
            origin_agent: OriginAgent::Compass,
            signal_type: SignalType::NoSignal,
            action_intent: ActionIntent::Ignore,
            lane: RelayLane::FastInterrupt,
            completeness: 0.0,
            confidence: 0.0,
            context_snapshot: snap,
            degradation_reason: Some("decision model returned refusal, unknown, or no usable answer".into()),
            topic: topic.to_string(),
            payload: String::new(),
        },
        CompassOutcome::Aligned => CallosalSignal {
            origin_agent: OriginAgent::Compass,
            signal_type: SignalType::Observation,
            action_intent: ActionIntent::Ignore,
            lane: RelayLane::FastInterrupt,
            completeness: 1.0,
            confidence: 1.0,
            context_snapshot: snap,
            degradation_reason: None,
            topic: topic.to_string(),
            payload: String::new(),
        },
        CompassOutcome::SoftDelta { message } => CallosalSignal {
            origin_agent: OriginAgent::Compass,
            signal_type: SignalType::Observation,
            action_intent: ActionIntent::Inform,
            lane: RelayLane::FastInterrupt,
            completeness: 0.9,
            confidence: 0.75,
            context_snapshot: snap,
            degradation_reason: None,
            topic: topic.to_string(),
            payload: message.clone(),
        },
        CompassOutcome::HardConflict { reason } | CompassOutcome::Dilemma { reason } => CallosalSignal {
            origin_agent: OriginAgent::Compass,
            signal_type: SignalType::Alert,
            action_intent: ActionIntent::Escalate,
            lane: RelayLane::FastInterrupt,
            completeness: 0.9,
            confidence: 0.9,
            context_snapshot: snap,
            degradation_reason: None,
            topic: topic.to_string(),
            payload: reason.clone(),
        },
    }
}
