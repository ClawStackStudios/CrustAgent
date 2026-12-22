use std::sync::Arc;

use serde_json::Value;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::brain::db::BrainDb;
use crate::brain::story::BrainService;
use crate::brain::types::{
    CompactionCheckpointRecord, MessageRecord, PermissionMode, WorkspaceRecord,
};
use crate::error::{CoreError, CoreResult};
use crate::events::{EventSink, HarnessEvent};
use crate::loop_engine::context::{
    assemble_chat_request, estimate_str_tokens,
};
use crate::loop_engine::nudges::pre_compaction_nudge;
use crate::openrouter::sse::StreamEvent;
use crate::openrouter::{ChatRequest, LlmClient, WireMessage};
use crate::security::boundary::WorkspaceBoundary;
use crate::security::redactor::Redactor;
use crate::tools::brain_tools::{
    exec_brain_forget, exec_brain_promote, exec_story_append, exec_story_reflect,
    exec_story_update_sections,
};

const MAX_STORY_FLUSH_STEPS: usize = 3;
const MAX_TOOL_OUTPUT_IN_SUMMARIZER: usize = 4_000;

/// Indivisible conversational unit ensuring compaction NEVER splits an
/// `(assistant_with_tool_calls + tool_results)` pair.
#[derive(Debug, Clone)]
pub struct AtomicUnit {
    pub messages: Vec<MessageRecord>,
    pub starts_with_user: bool,
    pub est_tokens: u64,
}

pub fn partition_atomic_units(messages: &[MessageRecord]) -> Vec<AtomicUnit> {
    let mut units = Vec::new();
    let mut i = 0usize;
    while i < messages.len() {
        let m = &messages[i];
        if m.role == "assistant" && m.tool_calls_json.as_deref().map(|s| !s.is_empty()).unwrap_or(false) {
            let mut group = vec![m.clone()];
            i += 1;
            while i < messages.len() && messages[i].role == "tool" {
                group.push(messages[i].clone());
                i += 1;
            }
            let est = group.iter().map(|g| estimate_str_tokens(&g.content) + 12).sum();
            units.push(AtomicUnit {
                messages: group,
                starts_with_user: false,
                est_tokens: est,
            });
        } else {
            let est = estimate_str_tokens(&m.content) + 12;
            let starts_with_user = m.role == "user";
            units.push(AtomicUnit {
                messages: vec![m.clone()],
                starts_with_user,
                est_tokens: est,
            });
            i += 1;
        }
    }
    units
}

/// Choose the index in `units` where the kept verbatim tail begins (`units[..cut]` is summarized,
/// `units[cut..]` stays verbatim). Returns `None` if nothing can be compacted safely.
pub fn choose_cutoff_unit(units: &[AtomicUnit], target_tail_tokens: u64) -> Option<usize> {
    if units.len() < 2 {
        return None;
    }
    let mut tail_tokens = 0u64;
    let mut raw_cut = units.len() - 1;
    for idx in (1..units.len()).rev() {
        tail_tokens += units[idx].est_tokens;
        raw_cut = idx;
        if tail_tokens >= target_tail_tokens {
            break;
        }
    }

    // Prefer snapping backward/at `raw_cut` to a `user` boundary while keeping >= 1 prefix unit
    for idx in (1..=raw_cut).rev() {
        if units[idx].starts_with_user {
            return Some(idx);
        }
    }
    // Mid-turn fallback: snap directly to `raw_cut` (guaranteed NOT inside an AssistantToolGroup)
    if raw_cut >= 1 {
        Some(raw_cut)
    } else {
        None
    }
}

/// Run full 3-phase compaction:
/// - Phase A: Ephemeral Brain-only Story Flush (max 3 steps; skipped gracefully on overflow/error)
/// - Phase B: Atomic-unit verbatim tail split
/// - Phase C: Rolling tool-free summarization + redacted SQLite checkpoint
#[allow(clippy::too_many_arguments)]
pub async fn run_compaction(
    db: &BrainDb,
    brain: &BrainService,
    llm: &Arc<dyn LlmClient>,
    redactor: &Arc<Redactor>,
    sink: &Arc<dyn EventSink>,
    workspace: &WorkspaceRecord,
    boundary: &WorkspaceBoundary,
    permission_mode: PermissionMode,
    conversation_id: &str,
    model_id: &str,
    context_limit: u64,
    supports_tools: bool,
    trigger: &str,
    cancel: CancellationToken,
) -> CoreResult<CompactionCheckpointRecord> {
    let prior_cp = db.latest_compaction_checkpoint(conversation_id)?;
    let post_cp_msgs = db.list_messages(conversation_id, prior_cp.as_ref().map(|c| c.up_to_seq))?;
    let units = partition_atomic_units(&post_cp_msgs);
    let target_tail = ((context_limit as f64) * 0.20) as u64;
    let cut_idx = choose_cutoff_unit(&units, target_tail.clamp(1_000, 16_000)).ok_or_else(|| {
        CoreError::Validation(
            "conversation does not yet have enough turns to compact cleanly".into(),
        )
    })?;

    // Phase A — Ephemeral Brain-Only Story Flush
    sink.emit(HarnessEvent::CompactionStarted {
        conversation_id: conversation_id.to_string(),
        trigger: trigger.to_string(),
        stage: "story_flush".to_string(),
    });

    if supports_tools {
        let flush_res = run_ephemeral_story_flush(
            brain,
            llm,
            sink,
            workspace,
            boundary,
            permission_mode,
            conversation_id,
            model_id,
            context_limit,
            prior_cp.as_ref(),
            &post_cp_msgs,
            cancel.clone(),
        )
        .await;
        if let Err(CoreError::Cancelled) = flush_res {
            return Err(CoreError::Cancelled);
        }
        // Any non-cancel flush error (e.g., 99% context overflow) degrades gracefully to Phase C
    }

    if cancel.is_cancelled() {
        return Err(CoreError::Cancelled);
    }

    // Phase B & C — Rolling Tool-Free Summarization
    sink.emit(HarnessEvent::CompactionStarted {
        conversation_id: conversation_id.to_string(),
        trigger: trigger.to_string(),
        stage: "summarizing".to_string(),
    });

    let prefix_msgs: Vec<&MessageRecord> = units[..cut_idx]
        .iter()
        .flat_map(|u| u.messages.iter())
        .collect();
    let last_summarized = *prefix_msgs
        .last()
        .ok_or_else(|| CoreError::Internal("empty compaction prefix".into()))?;

    let mut transcript = String::new();
    if let Some(prev) = &prior_cp {
        transcript.push_str("## Prior Checkpoint Summary\n");
        transcript.push_str(&prev.summary_markdown);
        transcript.push_str("\n\n");
    }
    transcript.push_str("## Messages to Compact\n");
    for m in &prefix_msgs {
        let body: String = if m.role == "tool" && m.content.len() > MAX_TOOL_OUTPUT_IN_SUMMARIZER {
            format!(
                "{} ... [truncated {} bytes]",
                &m.content[..MAX_TOOL_OUTPUT_IN_SUMMARIZER],
                m.content.len() - MAX_TOOL_OUTPUT_IN_SUMMARIZER
            )
        } else {
            m.content.clone()
        };
        transcript.push_str(&format!("[{}] {}\n\n", m.role.to_uppercase(), body));
    }

    let summary_req = ChatRequest {
        model: model_id.to_string(),
        stream: true,
        tools: None,
        usage: None,
        reasoning: None,
        messages: vec![
            WireMessage {
                role: "system".to_string(),
                content: Some(
                    "You are compacting an active software pair-programming session. Produce a concise, factual Markdown checkpoint using event segmentation and source monitoring:\n\
                     1. User Constraints & Corrections (strictly external directives, never merged into agent intent)\n\
                     2. Causal Turning Points & Tag-and-Capture (segment by prediction errors or goal shifts; keep one concrete file/symbol/command anchor + its immediate precondition per turning point)\n\
                     3. Verified File Paths, Symbols & Commands Run\n\
                     4. Negative/Failed Attempts & Open Uncertainties (preserve failures verbatim; never reframe failures as wins without downstream verification)\n\
                     5. Immediate Next Steps & pointer to project myStory.md.\n\
                     Do not invent details or flatter."
                        .to_string(),
                ),
                tool_calls: None,
                tool_call_id: None,
                reasoning_details: None,
            },
            WireMessage {
                role: "user".to_string(),
                content: Some(transcript),
                tool_calls: None,
                tool_call_id: None,
                reasoning_details: None,
            },
        ],
    };

    let (tx, mut rx) = mpsc::channel(64);
    let llm_clone = llm.clone();
    let cancel_clone = cancel.clone();
    let stream_task = tokio::spawn(async move { llm_clone.stream_chat(summary_req, cancel_clone, tx).await });

    let mut summary_text = String::new();
    while let Some(ev) = rx.recv().await {
        if let StreamEvent::TextDelta(t) = ev {
            summary_text.push_str(&t);
        }
    }
    stream_task
        .await
        .map_err(|e| CoreError::Internal(e.to_string()))??;

    let clean_summary = redactor.redact(summary_text.trim());
    if clean_summary.is_empty() {
        return Err(CoreError::OpenRouterUpstream(
            "compaction summarizer returned empty summary".into(),
        ));
    }
    let token_est = estimate_str_tokens(&clean_summary) as i64;
    let cp = db.save_compaction_checkpoint(
        conversation_id,
        &last_summarized.id,
        last_summarized.seq,
        &clean_summary,
        token_est,
    )?;

    let kept_tokens: u64 = units[cut_idx..].iter().map(|u| u.est_tokens).sum();
    let new_est = (token_est as u64) + kept_tokens + 2_000;
    sink.emit(HarnessEvent::CompactionCompleted {
        conversation_id: conversation_id.to_string(),
        checkpoint: cp.clone(),
        new_token_estimate: new_est,
    });

    Ok(cp)
}

#[allow(clippy::too_many_arguments)]
async fn run_ephemeral_story_flush(
    brain: &BrainService,
    llm: &Arc<dyn LlmClient>,
    sink: &Arc<dyn EventSink>,
    workspace: &WorkspaceRecord,
    boundary: &WorkspaceBoundary,
    permission_mode: PermissionMode,
    conversation_id: &str,
    model_id: &str,
    context_limit: u64,
    prior_cp: Option<&CompactionCheckpointRecord>,
    post_cp_msgs: &[MessageRecord],
    cancel: CancellationToken,
) -> CoreResult<()> {
    let (promoted, story) = brain.format_for_prompt(&workspace.id, context_limit).await?;
    let nudge = pre_compaction_nudge();
    let (mut req, _) = assemble_chat_request(
        model_id,
        true,
        true, // Brain tools ONLY — zero Permission Gates!
        workspace,
        boundary,
        permission_mode,
        &promoted,
        &story,
        prior_cp,
        post_cp_msgs,
        Some(&nudge),
    );

    for _step in 0..MAX_STORY_FLUSH_STEPS {
        if cancel.is_cancelled() {
            return Err(CoreError::Cancelled);
        }
        let (tx, mut rx) = mpsc::channel(64);
        let llm_c = llm.clone();
        let req_c = req.clone();
        let cancel_c = cancel.clone();
        let handle = tokio::spawn(async move { llm_c.stream_chat(req_c, cancel_c, tx).await });

        let mut assistant_text = String::new();
        let mut tool_calls = Vec::new();
        while let Some(ev) = rx.recv().await {
            match ev {
                StreamEvent::TextDelta(t) => assistant_text.push_str(&t),
                StreamEvent::StreamEnd { tool_calls: tcs, .. } => tool_calls = tcs,
                _ => {}
            }
        }
        handle
            .await
            .map_err(|e| CoreError::Internal(e.to_string()))??;

        if tool_calls.is_empty() {
            break;
        }

        let wire_tcs = tool_calls
            .iter()
            .map(|tc| crate::openrouter::WireToolCall {
                id: tc.id.clone(),
                call_type: "function".into(),
                function: crate::openrouter::WireToolFunction {
                    name: tc.name.clone(),
                    arguments: tc.arguments.clone(),
                },
            })
            .collect();
        req.messages.push(WireMessage {
            role: "assistant".into(),
            content: if assistant_text.is_empty() {
                None
            } else {
                Some(assistant_text)
            },
            tool_calls: Some(wire_tcs),
            tool_call_id: None,
            reasoning_details: None,
        });

        for tc in tool_calls {
            let parsed: Value = serde_json::from_str(&tc.arguments).unwrap_or_else(|_| Value::Object(Default::default()));
            let out = match tc.name.as_str() {
                "story_append" => {
                    let r = exec_story_append(brain, &workspace.id, conversation_id, &parsed).await;
                    if r.is_ok() {
                        sink.emit(HarnessEvent::BrainUpdated {
                            workspace_id: workspace.id.clone(),
                            scope: "story".into(),
                        });
                    }
                    r
                }
                "story_reflect" => exec_story_reflect(brain, &workspace.id, &parsed).await,
                "brain_promote" => {
                    let r = exec_brain_promote(brain, &workspace.name, &parsed).await;
                    if r.is_ok() {
                        sink.emit(HarnessEvent::BrainUpdated {
                            workspace_id: workspace.id.clone(),
                            scope: "promoted".into(),
                        });
                    }
                    r
                }
                "brain_forget" => exec_brain_forget(brain, &workspace.id, &parsed).await,
                "story_update_sections" => {
                    let r = exec_story_update_sections(
                        brain.db(),
                        brain.paths(),
                        &workspace.id,
                        conversation_id,
                        &parsed,
                    );
                    if r.is_ok() {
                        sink.emit(HarnessEvent::BrainUpdated {
                            workspace_id: workspace.id.clone(),
                            scope: "story".into(),
                        });
                    }
                    r
                }
                other => Err(CoreError::Validation(format!(
                    "tool '{other}' is unavailable during Story Flush"
                ))),
            };
            let content = match out {
                Ok(v) => v.to_string(),
                Err(e) => serde_json::json!({ "error": e.to_string() }).to_string(),
            };
            req.messages.push(WireMessage {
                role: "tool".into(),
                content: Some(content),
                tool_calls: None,
                tool_call_id: Some(tc.id),
                reasoning_details: None,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_msg(seq: i64, role: &str, tool_calls: Option<&str>, content: &str) -> MessageRecord {
        MessageRecord {
            id: format!("m{seq}"),
            conversation_id: "c1".into(),
            seq,
            role: role.into(),
            content: content.into(),
            reasoning: None,
            reasoning_details_json: None,
            tool_calls_json: tool_calls.map(str::to_string),
            tool_call_id: (role == "tool").then(|| "tc1".into()),
            prompt_tokens: None,
            completion_tokens: None,
            status: "complete".into(),
            created_at: "2026-12-05T00:00:00Z".into(),
        }
    }

    #[test]
    fn atomic_cutoff_never_splits_assistant_tool_group() {
        let msgs = vec![
            mk_msg(1, "user", None, "first prompt"),
            mk_msg(2, "assistant", Some("[{\"id\":\"tc1\"}]"), ""),
            mk_msg(3, "tool", None, &"x".repeat(4000)),
            mk_msg(4, "tool", None, &"y".repeat(4000)),
            mk_msg(5, "assistant", None, "done with first"),
            mk_msg(6, "user", None, "second prompt"),
            mk_msg(7, "assistant", None, "second reply"),
        ];
        let units = partition_atomic_units(&msgs);
        assert_eq!(units.len(), 5); // user, [asst+2tools], asst, user, asst
        assert_eq!(units[1].messages.len(), 3);

        let cut = choose_cutoff_unit(&units, 20).unwrap();
        assert_eq!(units[cut].messages[0].role, "user");
        assert_eq!(units[cut].messages[0].seq, 6);
    }
}
