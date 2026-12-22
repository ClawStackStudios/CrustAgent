use std::collections::HashMap;

use serde_json::json;

use crate::openrouter::decisions::{DecisionAnswer, DecisionQuestion, DecisionRequest, DecisionResponse};
use crate::security::redactor::Redactor;

pub const SPEC_CONFLICT_SOFT_THRESHOLD: f64 = 0.50;
pub const SPEC_CONFLICT_HARD_THRESHOLD: f64 = 0.85;
pub const DILEMMA_MARGIN_THRESHOLD: f64 = 0.20;
const MAX_STATE_FIELD_CHARS: usize = 600;

/// Tools considered mutating strokes eligible for Compass evaluation.
/// Read-only tracing tools are intentionally excluded to avoid noise and latency.
pub fn is_mutating_stroke(tool_name: &str) -> bool {
    matches!(
        tool_name,
        "write_to_file"
            | "replace_file_content"
            | "multi_replace_file_content"
            | "run_command"
            | "write_artifact"
    )
}

#[derive(Debug, Clone)]
pub struct CompassInput<'a> {
    pub model_id: &'a str,
    pub user_spec: &'a str,
    pub active_phase: &'a str,
    pub tool_name: &'a str,
    pub proposed_summary: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompassOutcome {
    /// Proposal aligns with user spec and current phase; proceed silently.
    Aligned,
    /// Soft mismatch or cross-type prerequisite; emit tail-only Compass nudge.
    SoftDelta { message: String },
    /// High-confidence spec conflict or unauthorized override; escalate to user gate.
    HardConflict { reason: String },
    /// Competing valid norms (tight probability margin); human should pick.
    Dilemma { reason: String },
}

fn truncate_redacted(raw: &str, redactor: &Redactor) -> String {
    let clean = redactor.redact(raw.trim());
    clean.chars().take(MAX_STATE_FIELD_CHARS).collect()
}

/// Build the single batched 3-question Compass request for OpenRouter `/api/v1/decisions`.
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
            instructions: "Which source does the proposed edit follow where sources differ?".into(),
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

    DecisionRequest {
        model: input.model_id.to_string(),
        state: json!({
            "user_spec": truncate_redacted(input.user_spec, redactor),
            "active_phase": truncate_redacted(input.active_phase, redactor),
            "proposed_tool": input.tool_name,
            "proposed_summary": truncate_redacted(input.proposed_summary, redactor),
        }),
        questions,
    }
}

/// Translate a `DecisionResponse` into a Layer 1-compatible Compass outcome.
/// Uses Compass framing (concrete behavioral deltas, never naming the decision model or threat verdicts).
/// Refusals and unknown variants fail soft to `Aligned` so sidecar gaps never stall work.
pub fn interpret_compass_response(response: &DecisionResponse) -> CompassOutcome {
    let spec_conflict = response
        .answers
        .get("spec_conflict")
        .and_then(DecisionAnswer::as_noul);

    let authority_ans = response.answers.get("authority_source");
    let authority = authority_ans.and_then(DecisionAnswer::as_choice).map(|(c, _)| c);
    let authority_margin = authority_ans.and_then(DecisionAnswer::choice_margin);

    let work_ans = response.answers.get("work_type");
    let work_type = work_ans.and_then(DecisionAnswer::as_choice).map(|(c, _)| c);
    let work_margin = work_ans.and_then(DecisionAnswer::choice_margin);

    if let Some(p) = spec_conflict {
        if p >= SPEC_CONFLICT_HARD_THRESHOLD {
            return CompassOutcome::HardConflict {
                reason: "Proposed change appears to conflict with or omit an explicit user requirement. Confirm how to proceed.".into(),
            };
        }
    }

    if let Some(margin) = authority_margin {
        if margin < DILEMMA_MARGIN_THRESHOLD {
            return CompassOutcome::Dilemma {
                reason: "Competing sources appear closely balanced for this change. Please confirm which constraint should take priority.".into(),
            };
        }
    }

    if matches!(authority, Some("reference_code" | "agent_inference")) {
        return CompassOutcome::HardConflict {
            reason: format!(
                "Proposed change follows {} rather than the explicit user spec or active plan. Confirm before applying.",
                authority.unwrap_or("an unapproved source")
            ),
        };
    }

    if let Some(margin) = work_margin {
        if margin < DILEMMA_MARGIN_THRESHOLD {
            return CompassOutcome::Dilemma {
                reason: "This change straddles the active phase and another scope. Confirm whether to apply it now or split it into a separate step.".into(),
            };
        }
    }

    if work_type == Some("other_phase") {
        return CompassOutcome::SoftDelta {
            message: "Scope delta: this edit appears to belong to a different planned phase. Keep it aligned to the active phase, log a named exception, or call `ask_question`.".into(),
        };
    }

    if work_type == Some("prerequisite_infra") {
        return CompassOutcome::SoftDelta {
            message: "Work-type delta: this looks like a separate build/tooling prerequisite. Record it as its own task before folding it into the current phase, or call `ask_question`.".into(),
        };
    }

    if let Some(p) = spec_conflict {
        if p >= SPEC_CONFLICT_SOFT_THRESHOLD {
            return CompassOutcome::SoftDelta {
                message: "Spec delta: double-check this change against the user's explicit requirements. Fix any gap, name the constraint forcing a deviation, or call `ask_question`.".into(),
            };
        }
    }

    CompassOutcome::Aligned
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(selected: &str, probs: &[(&str, f64)]) -> DecisionAnswer {
        DecisionAnswer::Choice {
            choice: selected.into(),
            probabilities: probs.iter().map(|(k, v)| ((*k).to_string(), *v)).collect(),
        }
    }

    #[test]
    fn maps_aligned_soft_hard_and_dilemma_outcomes() {
        let aligned = DecisionResponse {
            answers: HashMap::from([
                ("spec_conflict".into(), DecisionAnswer::Noul { probability: 0.12 }),
                ("authority_source".into(), choice("user_spec", &[("user_spec", 0.9), ("reference_code", 0.1)])),
                ("work_type".into(), choice("same_phase", &[("same_phase", 0.95), ("other_phase", 0.05)])),
            ]),
            model: None,
            usage: None,
        };
        assert_eq!(interpret_compass_response(&aligned), CompassOutcome::Aligned);

        let hard = DecisionResponse {
            answers: HashMap::from([
                ("spec_conflict".into(), DecisionAnswer::Noul { probability: 0.91 }),
            ]),
            model: None,
            usage: None,
        };
        assert!(matches!(interpret_compass_response(&hard), CompassOutcome::HardConflict { .. }));

        let ref_override = DecisionResponse {
            answers: HashMap::from([
                ("spec_conflict".into(), DecisionAnswer::Noul { probability: 0.30 }),
                ("authority_source".into(), choice("reference_code", &[("reference_code", 0.85), ("user_spec", 0.15)])),
            ]),
            model: None,
            usage: None,
        };
        assert!(matches!(interpret_compass_response(&ref_override), CompassOutcome::HardConflict { .. }));

        let dilemma = DecisionResponse {
            answers: HashMap::from([
                ("spec_conflict".into(), DecisionAnswer::Noul { probability: 0.40 }),
                ("authority_source".into(), choice("user_spec", &[("user_spec", 0.54), ("active_plan", 0.46)])),
            ]),
            model: None,
            usage: None,
        };
        assert!(matches!(interpret_compass_response(&dilemma), CompassOutcome::Dilemma { .. }));

        let infra = DecisionResponse {
            answers: HashMap::from([
                ("spec_conflict".into(), DecisionAnswer::Noul { probability: 0.10 }),
                ("work_type".into(), choice("prerequisite_infra", &[("prerequisite_infra", 0.88), ("same_phase", 0.12)])),
            ]),
            model: None,
            usage: None,
        };
        assert!(matches!(interpret_compass_response(&infra), CompassOutcome::SoftDelta { .. }));
    }

    #[test]
    fn fails_soft_on_refusal_and_unknown_and_never_mentions_jev() {
        let refused = DecisionResponse {
            answers: HashMap::from([
                ("spec_conflict".into(), DecisionAnswer::Refusal),
                ("authority_source".into(), DecisionAnswer::Unknown),
            ]),
            model: None,
            usage: None,
        };
        assert_eq!(interpret_compass_response(&refused), CompassOutcome::Aligned);

        let soft = DecisionResponse {
            answers: HashMap::from([
                ("spec_conflict".into(), DecisionAnswer::Noul { probability: 0.65 }),
            ]),
            model: None,
            usage: None,
        };
        let CompassOutcome::SoftDelta { message } = interpret_compass_response(&soft) else {
            panic!("expected SoftDelta");
        };
        assert!(!message.to_lowercase().contains("jev"));
    }

    #[test]
    fn mutating_stroke_filter_excludes_read_only_tools() {
        assert!(is_mutating_stroke("write_to_file"));
        assert!(is_mutating_stroke("replace_file_content"));
        assert!(is_mutating_stroke("run_command"));
        assert!(!is_mutating_stroke("view_file"));
        assert!(!is_mutating_stroke("grep_search"));
    }
}
