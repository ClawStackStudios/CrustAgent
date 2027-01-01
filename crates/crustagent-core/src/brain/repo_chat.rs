use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

use crate::brain::db::BrainDb;
use std::collections::HashMap;

use crate::brain::types::{
    CompactionCheckpointRecord, ConversationRecord, GoalStatus, MessageRecord, PlanMode,
    ReasoningEffort, SessionMode, ToolRunRecord, WorkspaceConversationsGroup,
};
use crate::error::{CoreError, CoreResult};

pub(super) const CONV_COLS: &str = "id, workspace_id, title, model_id, turn_count, tool_call_count,     last_story_write_tool_count, last_reflect_tool_count, session_mode, session_intent,     goal_status, goal_prompt, goal_continuations, goal_started_at, plan_mode, created_at, updated_at, reasoning_effort";

impl BrainDb {
    pub fn create_conversation(
        &self,
        workspace_id: &str,
        title: &str,
        model_id: Option<&str>,
    ) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO conversations (id, workspace_id, title, model_id, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![id, workspace_id, title, model_id, now, now],
            )?;
            Ok(ConversationRecord {
                id,
                workspace_id: workspace_id.to_string(),
                title: title.to_string(),
                model_id: model_id.map(str::to_string),
                turn_count: 0,
                tool_call_count: 0,
                last_story_write_tool_count: 0,
                last_reflect_tool_count: 0,
                session_mode: SessionMode::Normal,
                session_intent: None,
                goal_status: GoalStatus::Inactive,
                goal_prompt: None,
                goal_continuations: 0,
                goal_started_at: None,
                plan_mode: PlanMode::Inactive,
                reasoning_effort: ReasoningEffort::Low,
                created_at: now.clone(),
                updated_at: now,
            })
        })
    }

    pub fn get_conversation(&self, conv_id: &str) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            conn.query_row(
                &format!("SELECT {CONV_COLS} FROM conversations WHERE id = ?1"),
                params![conv_id],
                map_conversation,
            )
            .optional()?
            .ok_or_else(|| CoreError::NotFound(format!("conversation {conv_id}")))
        })
    }

    pub fn list_conversations(
        &self,
        workspace_id: &str,
        query: Option<&str>,
    ) -> CoreResult<Vec<ConversationRecord>> {
        self.with_conn(|conn| {
            let q = query.map(str::trim).filter(|s| !s.is_empty());
            if let Some(pattern) = q {
                let like = format!("%{pattern}%");
                let sql = format!("SELECT {CONV_COLS} FROM conversations WHERE workspace_id = ?1 AND archived_at IS NULL AND title LIKE ?2 ORDER BY updated_at DESC");
                let mut stmt = conn.prepare(&sql)?;
                let rows = stmt.query_map(params![workspace_id, like], map_conversation)?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?)
            } else {
                let sql = format!("SELECT {CONV_COLS} FROM conversations WHERE workspace_id = ?1 AND archived_at IS NULL ORDER BY updated_at DESC");
                let mut stmt = conn.prepare(&sql)?;
                let rows = stmt.query_map(params![workspace_id], map_conversation)?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?)
            }
        })
    }

    pub fn list_all_workspace_conversations(
        &self,
        query: Option<&str>,
    ) -> CoreResult<Vec<WorkspaceConversationsGroup>> {
        self.with_conn(|conn| {
            let q = query.map(str::trim).filter(|s| !s.is_empty());
            let records: Vec<ConversationRecord> = if let Some(pattern) = q {
                let like = format!("%{pattern}%");
                let sql = format!("SELECT {CONV_COLS} FROM conversations WHERE archived_at IS NULL AND title LIKE ?1 ORDER BY updated_at DESC");
                let mut stmt = conn.prepare(&sql)?;
                let rows = stmt.query_map(params![like], map_conversation)?;
                rows.collect::<Result<Vec<_>, _>>()?
            } else {
                let sql = format!("SELECT {CONV_COLS} FROM conversations WHERE archived_at IS NULL ORDER BY updated_at DESC");
                let mut stmt = conn.prepare(&sql)?;
                let rows = stmt.query_map([], map_conversation)?;
                rows.collect::<Result<Vec<_>, _>>()?
            };
            let mut groups: Vec<WorkspaceConversationsGroup> = Vec::new();
            let mut idx_by_ws: HashMap<String, usize> = HashMap::new();
            for rec in records {
                if let Some(&idx) = idx_by_ws.get(&rec.workspace_id) {
                    groups[idx].conversations.push(rec);
                } else {
                    idx_by_ws.insert(rec.workspace_id.clone(), groups.len());
                    groups.push(WorkspaceConversationsGroup {
                        workspace_id: rec.workspace_id.clone(),
                        conversations: vec![rec],
                    });
                }
            }
            Ok(groups)
        })
    }

    pub fn set_conversation_session_mode(
        &self,
        conv_id: &str,
        mode: SessionMode,
        intent: Option<&str>,
    ) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            let now = Utc::now().to_rfc3339();
            let n = conn.execute(
                "UPDATE conversations SET session_mode = ?2, session_intent = ?3, updated_at = ?4 WHERE id = ?1",
                params![conv_id, mode.as_str(), intent, now],
            )?;
            if n == 0 {
                return Err(CoreError::NotFound(format!("conversation {conv_id}")));
            }
            Ok(())
        })?;
        self.get_conversation(conv_id)
    }

    pub fn set_goal_state(
        &self, conv_id: &str, status: GoalStatus, prompt: Option<&str>, continuations: i64, started_at: Option<&str>,
    ) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            let n = conn.execute(
                "UPDATE conversations SET goal_status = ?2, goal_prompt = ?3, goal_continuations = ?4, goal_started_at = ?5, updated_at = ?6 WHERE id = ?1",
                params![conv_id, status.as_str(), prompt, continuations, started_at, Utc::now().to_rfc3339()],
            )?;
            if n == 0 { return Err(CoreError::NotFound(format!("conversation {conv_id}"))); }
            Ok(())
        })?;
        self.get_conversation(conv_id)
    }

    pub fn increment_goal_continuations(&self, conv_id: &str) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            let n = conn.execute(
                "UPDATE conversations SET goal_continuations = goal_continuations + 1, updated_at = ?2 WHERE id = ?1",
                params![conv_id, Utc::now().to_rfc3339()],
            )?;
            if n == 0 { return Err(CoreError::NotFound(format!("conversation {conv_id}"))); }
            Ok(())
        })?;
        self.get_conversation(conv_id)
    }

    pub fn set_plan_mode(&self, conv_id: &str, plan_mode: PlanMode) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            let n = conn.execute(
                "UPDATE conversations SET plan_mode = ?2, updated_at = ?3 WHERE id = ?1",
                params![conv_id, plan_mode.as_str(), Utc::now().to_rfc3339()],
            )?;
            if n == 0 { return Err(CoreError::NotFound(format!("conversation {conv_id}"))); }
            Ok(())
        })?;
        self.get_conversation(conv_id)
    }

    pub fn set_conversation_reasoning_effort(
        &self,
        conv_id: &str,
        effort: ReasoningEffort,
    ) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            let n = conn.execute(
                "UPDATE conversations SET reasoning_effort = ?2, updated_at = ?3 WHERE id = ?1",
                params![conv_id, effort.as_str(), Utc::now().to_rfc3339()],
            )?;
            if n == 0 { return Err(CoreError::NotFound(format!("conversation {conv_id}"))); }
            Ok(())
        })?;
        self.get_conversation(conv_id)
    }

    pub fn rename_conversation(&self, conv_id: &str, title: &str) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            let now = Utc::now().to_rfc3339();
            let n = conn.execute(
                "UPDATE conversations SET title = ?2, updated_at = ?3 WHERE id = ?1",
                params![conv_id, title, now],
            )?;
            if n == 0 {
                return Err(CoreError::NotFound(format!("conversation {conv_id}")));
            }
            Ok(())
        })?;
        self.get_conversation(conv_id)
    }

    pub fn update_conversation_model(
        &self,
        conv_id: &str,
        model_id: &str,
    ) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            let now = Utc::now().to_rfc3339();
            let n = conn.execute(
                "UPDATE conversations SET model_id = ?2, updated_at = ?3 WHERE id = ?1",
                params![conv_id, model_id, now],
            )?;
            if n == 0 {
                return Err(CoreError::NotFound(format!("conversation {conv_id}")));
            }
            Ok(())
        })?;
        self.get_conversation(conv_id)
    }

    pub fn delete_conversation(&self, conv_id: &str) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM conversations WHERE id = ?1", params![conv_id])?;
            Ok(())
        })
    }

    pub fn increment_conversation_counters(
        &self,
        conv_id: &str,
        turn_delta: i64,
        tool_delta: i64,
        mark_story_write: bool,
        mark_reflect: bool,
    ) -> CoreResult<ConversationRecord> {
        self.with_conn(|conn| {
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "UPDATE conversations
                 SET turn_count = turn_count + ?2,
                     tool_call_count = tool_call_count + ?3,
                     last_story_write_tool_count = CASE WHEN ?4 = 1 THEN tool_call_count + ?3 ELSE last_story_write_tool_count END,
                     last_reflect_tool_count = CASE WHEN ?5 = 1 THEN tool_call_count + ?3 ELSE last_reflect_tool_count END,
                     updated_at = ?6
                 WHERE id = ?1",
                params![
                    conv_id,
                    turn_delta,
                    tool_delta,
                    mark_story_write as i64,
                    mark_reflect as i64,
                    now
                ],
            )?;
            Ok(())
        })?;
        self.get_conversation(conv_id)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn append_message(
        &self,
        conv_id: &str,
        role: &str,
        content: &str,
        reasoning: Option<&str>,
        reasoning_details_json: Option<&str>,
        tool_calls_json: Option<&str>,
        tool_call_id: Option<&str>,
        prompt_tokens: Option<i64>,
        completion_tokens: Option<i64>,
        status: &str,
    ) -> CoreResult<MessageRecord> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let seq: i64 = tx.query_row(
                "SELECT COALESCE(MAX(seq), 0) + 1 FROM messages WHERE conversation_id = ?1",
                params![conv_id],
                |r| r.get(0),
            )?;
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            tx.execute(
                "INSERT INTO messages (
                    id, conversation_id, seq, role, content, reasoning, reasoning_details_json,
                    tool_calls_json, tool_call_id, prompt_tokens, completion_tokens, status, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    id, conv_id, seq, role, content, reasoning, reasoning_details_json,
                    tool_calls_json, tool_call_id, prompt_tokens, completion_tokens, status, now
                ],
            )?;
            tx.execute(
                "UPDATE conversations SET updated_at = ?2 WHERE id = ?1",
                params![conv_id, now],
            )?;
            tx.commit()?;
            Ok(MessageRecord {
                id,
                conversation_id: conv_id.to_string(),
                seq,
                role: role.to_string(),
                content: content.to_string(),
                reasoning: reasoning.map(str::to_string),
                reasoning_details_json: reasoning_details_json.map(str::to_string),
                tool_calls_json: tool_calls_json.map(str::to_string),
                tool_call_id: tool_call_id.map(str::to_string),
                prompt_tokens,
                completion_tokens,
                status: status.to_string(),
                created_at: now,
            })
        })
    }

    pub fn list_messages(
        &self,
        conv_id: &str,
        after_seq: Option<i64>,
    ) -> CoreResult<Vec<MessageRecord>> {
        self.with_conn(|conn| {
            let min_seq = after_seq.unwrap_or(0);
            let mut stmt = conn.prepare(
                "SELECT id, conversation_id, seq, role, content, reasoning, reasoning_details_json,
                        tool_calls_json, tool_call_id, prompt_tokens, completion_tokens, status, created_at
                 FROM messages WHERE conversation_id = ?1 AND seq > ?2 ORDER BY seq ASC",
            )?;
            let rows = stmt.query_map(params![conv_id, min_seq], map_message)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn insert_tool_run(&self, run: &ToolRunRecord) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO tool_runs (
                    id, conversation_id, message_id, provider_call_id, call_index, tool_name,
                    tool_summary, args_json, result_json, gate_decision, status, duration_ms, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    run.id, run.conversation_id, run.message_id, run.provider_call_id,
                    run.call_index, run.tool_name, run.tool_summary, run.args_json,
                    run.result_json, run.gate_decision, run.status, run.duration_ms, run.created_at
                ],
            )?;
            Ok(())
        })
    }

    pub fn update_tool_run(
        &self,
        id: &str,
        gate_decision: &str,
        status: &str,
        result_json: Option<&str>,
        duration_ms: Option<i64>,
    ) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE tool_runs SET gate_decision = ?2, status = ?3, result_json = ?4, duration_ms = ?5 WHERE id = ?1",
                params![id, gate_decision, status, result_json, duration_ms],
            )?;
            Ok(())
        })
    }

    pub fn list_tool_runs(&self, conv_id: &str) -> CoreResult<Vec<ToolRunRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, conversation_id, message_id, provider_call_id, call_index, tool_name,
                        tool_summary, args_json, result_json, gate_decision, status, duration_ms, created_at
                 FROM tool_runs WHERE conversation_id = ?1 ORDER BY created_at ASC, call_index ASC",
            )?;
            let rows = stmt.query_map(params![conv_id], |r| {
                Ok(ToolRunRecord {
                    id: r.get(0)?,
                    conversation_id: r.get(1)?,
                    message_id: r.get(2)?,
                    provider_call_id: r.get(3)?,
                    call_index: r.get(4)?,
                    tool_name: r.get(5)?,
                    tool_summary: r.get(6)?,
                    args_json: r.get(7)?,
                    result_json: r.get(8)?,
                    gate_decision: r.get(9)?,
                    status: r.get(10)?,
                    duration_ms: r.get(11)?,
                    created_at: r.get(12)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn save_compaction_checkpoint(
        &self,
        conv_id: &str,
        up_to_message_id: &str,
        up_to_seq: i64,
        summary_markdown: &str,
        token_estimate: i64,
    ) -> CoreResult<CompactionCheckpointRecord> {
        self.with_conn(|conn| {
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO compaction_checkpoints (id, conversation_id, up_to_message_id, up_to_seq, summary_markdown, token_estimate, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![id, conv_id, up_to_message_id, up_to_seq, summary_markdown, token_estimate, now],
            )?;
            Ok(CompactionCheckpointRecord {
                id,
                conversation_id: conv_id.to_string(),
                up_to_message_id: up_to_message_id.to_string(),
                up_to_seq,
                summary_markdown: summary_markdown.to_string(),
                token_estimate,
                created_at: now,
            })
        })
    }

    pub fn latest_compaction_checkpoint(
        &self,
        conv_id: &str,
    ) -> CoreResult<Option<CompactionCheckpointRecord>> {
        self.with_conn(|conn| {
            Ok(conn
                .query_row(
                    "SELECT id, conversation_id, up_to_message_id, up_to_seq, summary_markdown, token_estimate, created_at
                     FROM compaction_checkpoints WHERE conversation_id = ?1 ORDER BY up_to_seq DESC LIMIT 1",
                    params![conv_id],
                    |r| {
                        Ok(CompactionCheckpointRecord {
                            id: r.get(0)?,
                            conversation_id: r.get(1)?,
                            up_to_message_id: r.get(2)?,
                            up_to_seq: r.get(3)?,
                            summary_markdown: r.get(4)?,
                            token_estimate: r.get(5)?,
                            created_at: r.get(6)?,
                        })
                    },
                )
                .optional()?)
        })
    }
}

pub(super) fn map_conversation(r: &rusqlite::Row<'_>) -> rusqlite::Result<ConversationRecord> {
    let mode_str: String = r.get(8)?;
    let goal_str: String = r.get(10)?;
    let plan_str: String = r.get(14)?;
    let reasoning_str: String = r.get(17)?;
    Ok(ConversationRecord {
        id: r.get(0)?,
        workspace_id: r.get(1)?,
        title: r.get(2)?,
        model_id: r.get(3)?,
        turn_count: r.get(4)?,
        tool_call_count: r.get(5)?,
        last_story_write_tool_count: r.get(6)?,
        last_reflect_tool_count: r.get(7)?,
        session_mode: SessionMode::parse(&mode_str),
        session_intent: r.get(9)?,
        goal_status: GoalStatus::parse(&goal_str),
        goal_prompt: r.get(11)?,
        goal_continuations: r.get(12)?,
        goal_started_at: r.get(13)?,
        plan_mode: PlanMode::parse(&plan_str),
        reasoning_effort: ReasoningEffort::parse(&reasoning_str),
        created_at: r.get(15)?,
        updated_at: r.get(16)?,
    })
}

fn map_message(r: &rusqlite::Row<'_>) -> rusqlite::Result<MessageRecord> {
    Ok(MessageRecord {
        id: r.get(0)?,
        conversation_id: r.get(1)?,
        seq: r.get(2)?,
        role: r.get(3)?,
        content: r.get(4)?,
        reasoning: r.get(5)?,
        reasoning_details_json: r.get(6)?,
        tool_calls_json: r.get(7)?,
        tool_call_id: r.get(8)?,
        prompt_tokens: r.get(9)?,
        completion_tokens: r.get(10)?,
        status: r.get(11)?,
        created_at: r.get(12)?,
    })
}
