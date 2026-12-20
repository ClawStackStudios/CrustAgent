use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::security::redactor::Redactor;

const MAX_QUESTIONS: usize = 5;
const MIN_OPTIONS: usize = 2;
const MAX_OPTIONS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionItem {
    pub question: String,
    pub options: Vec<String>,
    #[serde(default)]
    pub is_multi_select: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionAnswer {
    pub question: String,
    #[serde(default)]
    pub selected: Vec<String>,
    #[serde(default)]
    pub custom_text: Option<String>,
    #[serde(default)]
    pub skipped: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionResolution {
    #[serde(default)]
    pub answers: Vec<QuestionAnswer>,
    #[serde(default)]
    pub skipped_all: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PendingQuestionSnapshot {
    pub question_id: String,
    pub conversation_id: String,
    pub turn_id: String,
    pub tool_run_id: String,
    pub questions: Vec<QuestionItem>,
}

struct PendingQuestionEntry {
    tx: oneshot::Sender<QuestionResolution>,
}

/// Async human-in-the-loop clarification coordinator (mirrors `GateCoordinator`).
/// Uses `std::sync::Mutex` (never held across `.await`), insert-before-emit ordering,
/// and RAII cleanup on cancellation.
#[derive(Clone, Default)]
pub struct QuestionCoordinator {
    pending: Arc<Mutex<HashMap<String, PendingQuestionEntry>>>,
}

struct PendingGuard {
    map: Arc<Mutex<HashMap<String, PendingQuestionEntry>>>,
    id: String,
}

impl Drop for PendingGuard {
    fn drop(&mut self) {
        if let Ok(mut g) = self.map.lock() {
            g.remove(&self.id);
        }
    }
}

impl QuestionCoordinator {
    pub async fn ask<F>(
        &self,
        conversation_id: &str,
        turn_id: &str,
        tool_run_id: &str,
        questions: Vec<QuestionItem>,
        cancel: &CancellationToken,
        on_emit: F,
    ) -> CoreResult<QuestionResolution>
    where
        F: FnOnce(&PendingQuestionSnapshot),
    {
        let question_id = Uuid::new_v4().to_string();
        let (tx, rx) = oneshot::channel();
        let snapshot = PendingQuestionSnapshot {
            question_id: question_id.clone(),
            conversation_id: conversation_id.to_string(),
            turn_id: turn_id.to_string(),
            tool_run_id: tool_run_id.to_string(),
            questions,
        };

        {
            let mut g = self.pending.lock().unwrap_or_else(|p| p.into_inner());
            g.insert(question_id.clone(), PendingQuestionEntry { tx });
        }
        let _guard = PendingGuard {
            map: self.pending.clone(),
            id: question_id,
        };

        on_emit(&snapshot);

        tokio::select! {
            biased;
            _ = cancel.cancelled() => Err(CoreError::Cancelled),
            res = rx => res.map_err(|_| CoreError::Cancelled),
        }
    }

    pub fn resolve(&self, question_id: &str, resolution: QuestionResolution) -> CoreResult<bool> {
        let entry = {
            let mut g = self.pending.lock().unwrap_or_else(|p| p.into_inner());
            g.remove(question_id)
        };
        let Some(e) = entry else {
            return Err(CoreError::NotFound(format!("pending question '{question_id}'")));
        };
        Ok(e.tx.send(resolution).is_ok())
    }

    pub fn cancel_all(&self) {
        let entries: Vec<PendingQuestionEntry> = {
            let mut g = self.pending.lock().unwrap_or_else(|p| p.into_inner());
            g.drain().map(|(_, v)| v).collect()
        };
        drop(entries);
    }
}

pub fn parse_questions(args: &Value) -> CoreResult<Vec<QuestionItem>> {
    let arr = args
        .get("questions")
        .and_then(Value::as_array)
        .ok_or_else(|| CoreError::Validation("missing required 'questions' array".into()))?;
    if arr.is_empty() || arr.len() > MAX_QUESTIONS {
        return Err(CoreError::Validation(format!(
            "'questions' must contain 1..={MAX_QUESTIONS} items"
        )));
    }

    let mut out = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let q = item
            .get("question")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| CoreError::Validation(format!("question {idx} missing non-empty text")))?;
        let opts_arr = item
            .get("options")
            .and_then(Value::as_array)
            .ok_or_else(|| CoreError::Validation(format!("question {idx} missing 'options' array")))?;
        if opts_arr.len() < MIN_OPTIONS || opts_arr.len() > MAX_OPTIONS {
            return Err(CoreError::Validation(format!(
                "question {idx} must have {MIN_OPTIONS}..={MAX_OPTIONS} options"
            )));
        }
        let mut options = Vec::with_capacity(opts_arr.len());
        for opt in opts_arr {
            let s = opt
                .as_str()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| CoreError::Validation(format!("question {idx} has empty option")))?;
            options.push(s.to_string());
        }
        let is_multi_select = item
            .get("is_multi_select")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        out.push(QuestionItem {
            question: q.to_string(),
            options,
            is_multi_select,
        });
    }
    Ok(out)
}

pub fn format_resolution_json(res: &QuestionResolution, redactor: &Redactor) -> Value {
    let answers: Vec<Value> = res
        .answers
        .iter()
        .map(|a| {
            let selected: Vec<String> = a.selected.iter().map(|s| redactor.redact(s)).collect();
            json!({
                "question": redactor.redact(&a.question),
                "selected": selected,
                "custom_text": a.custom_text.as_deref().map(|t| redactor.redact(t)),
                "skipped": a.skipped,
            })
        })
        .collect();
    json!({
        "skipped_all": res.skipped_all,
        "answers": answers,
    })
}

pub async fn exec_ask_question(ctx: &crate::tools::ToolContext<'_>, args: &Value) -> CoreResult<Value> {
    let questions = parse_questions(args)?;
    let sink_q = ctx.event_sink.clone();
    let seq_q = (ctx.next_seq)();
    let qid_slot = Arc::new(Mutex::new(String::new()));
    let qid_capture = qid_slot.clone();

    let res = ctx
        .gate
        .questions()
        .ask(ctx.conversation_id, ctx.turn_id, ctx.tool_run_id, questions, &ctx.cancel, move |snap| {
            if let Ok(mut g) = qid_capture.lock() {
                *g = snap.question_id.clone();
            }
            sink_q.emit(crate::events::HarnessEvent::QuestionRequested {
                conversation_id: snap.conversation_id.clone(),
                turn_id: snap.turn_id.clone(),
                seq: seq_q,
                question_id: snap.question_id.clone(),
                tool_run_id: snap.tool_run_id.clone(),
                questions: snap.questions.clone(),
            });
        })
        .await?;

    let question_id = qid_slot.lock().map(|g| g.clone()).unwrap_or_default();
    ctx.event_sink.emit(crate::events::HarnessEvent::QuestionResolved {
        conversation_id: ctx.conversation_id.to_string(),
        turn_id: ctx.turn_id.to_string(),
        seq: (ctx.next_seq)(),
        question_id,
        skipped_all: res.skipped_all,
    });
    Ok(format_resolution_json(&res, ctx.redactor))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_validates_question_and_option_bounds() {
        assert!(parse_questions(&json!({ "questions": [] })).is_err());
        assert!(parse_questions(&json!({
            "questions": [{ "question": "Pick one", "options": ["Only one"] }]
        }))
        .is_err());

        let parsed = parse_questions(&json!({
            "questions": [{
                "question": "Which approach?",
                "options": ["(Recommended) A", "B"],
                "is_multi_select": false
            }]
        }))
        .unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].options.len(), 2);
    }

    #[tokio::test]
    async fn coordinator_resolves_and_unblocks_on_cancel() {
        let coord = QuestionCoordinator::default();
        let coord_bg = coord.clone();
        let cancel = CancellationToken::new();
        let questions = vec![QuestionItem {
            question: "Proceed?".into(),
            options: vec!["Yes".into(), "No".into()],
            is_multi_select: false,
        }];

        let res = coord
            .ask("c1", "t1", "tr1", questions.clone(), &cancel, |snap| {
                let qid = snap.question_id.clone();
                let c = coord_bg.clone();
                tokio::spawn(async move {
                    c.resolve(
                        &qid,
                        QuestionResolution {
                            skipped_all: false,
                            answers: vec![QuestionAnswer {
                                question: "Proceed?".into(),
                                selected: vec!["Yes".into()],
                                custom_text: None,
                                skipped: false,
                            }],
                        },
                    )
                    .unwrap();
                });
            })
            .await
            .unwrap();
        assert_eq!(res.answers[0].selected, vec!["Yes"]);

        let cancel2 = CancellationToken::new();
        let c2 = cancel2.clone();
        let err = coord
            .ask("c1", "t1", "tr2", questions, &cancel2, |_| {
                c2.cancel();
            })
            .await;
        assert!(matches!(err, Err(CoreError::Cancelled)));
    }
}
