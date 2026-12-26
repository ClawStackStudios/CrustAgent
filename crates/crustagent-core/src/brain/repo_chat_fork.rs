use std::collections::HashMap;

use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

use crate::brain::db::BrainDb;
use crate::brain::types::ConversationRecord;
use crate::error::{CoreError, CoreResult};

struct CopiedMessage {
    old_id: String,
    new_id: String,
    seq: i64,
    role: String,
    content: String,
    reasoning: Option<String>,
    reasoning_details_json: Option<String>,
    tool_calls_json: Option<String>,
    tool_call_id: Option<String>,
    prompt_tokens: Option<i64>,
    completion_tokens: Option<i64>,
    status: String,
    created_at: String,
}

impl BrainDb {
    /// Transactionally forks `source_conv_id` up to and including `up_to_message_id`.
    /// Copies matching messages and their associated `tool_runs` with fresh IDs.
    pub fn fork_conversation(
        &self,
        source_conv_id: &str,
        up_to_message_id: &str,
    ) -> CoreResult<ConversationRecord> {
        let new_conv_id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        self.with_conn(|conn| {
            let tx = conn.transaction()?;

            let (workspace_id, title, model_id): (String, String, Option<String>) = tx
                .query_row(
                    "SELECT workspace_id, title, model_id FROM conversations WHERE id = ?1",
                    params![source_conv_id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?
                .ok_or_else(|| CoreError::NotFound(format!("conversation {source_conv_id}")))?;

            let target_seq: i64 = tx
                .query_row(
                    "SELECT seq FROM messages WHERE conversation_id = ?1 AND id = ?2",
                    params![source_conv_id, up_to_message_id],
                    |r| r.get(0),
                )
                .optional()?
                .ok_or_else(|| {
                    CoreError::NotFound(format!(
                        "message {up_to_message_id} in conversation {source_conv_id}"
                    ))
                })?;

            let copied_msgs: Vec<CopiedMessage> = {
                let mut stmt = tx.prepare(
                    "SELECT id, seq, role, content, reasoning, reasoning_details_json,
                            tool_calls_json, tool_call_id, prompt_tokens, completion_tokens,
                            status, created_at
                     FROM messages
                     WHERE conversation_id = ?1 AND seq <= ?2
                     ORDER BY seq ASC",
                )?;
                let rows = stmt.query_map(params![source_conv_id, target_seq], |r| {
                    Ok(CopiedMessage {
                        old_id: r.get(0)?,
                        new_id: Uuid::new_v4().to_string(),
                        seq: r.get(1)?,
                        role: r.get(2)?,
                        content: r.get(3)?,
                        reasoning: r.get(4)?,
                        reasoning_details_json: r.get(5)?,
                        tool_calls_json: r.get(6)?,
                        tool_call_id: r.get(7)?,
                        prompt_tokens: r.get(8)?,
                        completion_tokens: r.get(9)?,
                        status: r.get(10)?,
                        created_at: r.get(11)?,
                    })
                })?;
                rows.collect::<Result<Vec<_>, _>>()?
            };

            let turn_count = copied_msgs.iter().filter(|m| m.role == "user").count() as i64;
            let fork_title = format!("{title} (fork)");

            tx.execute(
                "INSERT INTO conversations (id, workspace_id, title, model_id, turn_count, tool_call_count, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7)",
                params![new_conv_id, workspace_id, fork_title, model_id, turn_count, now, now],
            )?;

            let mut msg_id_map: HashMap<String, String> = HashMap::with_capacity(copied_msgs.len());
            for m in &copied_msgs {
                tx.execute(
                    "INSERT INTO messages (
                        id, conversation_id, seq, role, content, reasoning, reasoning_details_json,
                        tool_calls_json, tool_call_id, prompt_tokens, completion_tokens, status, created_at
                     ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                    params![
                        m.new_id, new_conv_id, m.seq, m.role, m.content, m.reasoning,
                        m.reasoning_details_json, m.tool_calls_json, m.tool_call_id,
                        m.prompt_tokens, m.completion_tokens, m.status, m.created_at
                    ],
                )?;
                msg_id_map.insert(m.old_id.clone(), m.new_id.clone());
            }

            let mut copied_tools: i64 = 0;
            {
                let mut stmt = tx.prepare(
                    "SELECT message_id, provider_call_id, call_index, tool_name, tool_summary,
                            args_json, result_json, gate_decision, status, duration_ms, created_at
                     FROM tool_runs
                     WHERE conversation_id = ?1
                     ORDER BY created_at ASC, call_index ASC",
                )?;
                let rows = stmt.query_map(params![source_conv_id], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, Option<String>>(6)?,
                        r.get::<_, String>(7)?,
                        r.get::<_, String>(8)?,
                        r.get::<_, Option<i64>>(9)?,
                        r.get::<_, String>(10)?,
                    ))
                })?;
                for row in rows {
                    let (
                        old_msg_id, provider_call_id, call_index, tool_name, tool_summary,
                        args_json, result_json, gate_decision, status, duration_ms, created_at,
                    ) = row?;
                    let Some(new_msg_id) = msg_id_map.get(&old_msg_id) else {
                        continue;
                    };
                    let new_tool_id = Uuid::new_v4().to_string();
                    tx.execute(
                        "INSERT INTO tool_runs (
                            id, conversation_id, message_id, provider_call_id, call_index, tool_name,
                            tool_summary, args_json, result_json, gate_decision, status, duration_ms, created_at
                         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                        params![
                            new_tool_id, new_conv_id, new_msg_id, provider_call_id, call_index,
                            tool_name, tool_summary, args_json, result_json, gate_decision,
                            status, duration_ms, created_at
                        ],
                    )?;
                    copied_tools += 1;
                }
            }

            tx.execute(
                "UPDATE conversations SET tool_call_count = ?2 WHERE id = ?1",
                params![new_conv_id, copied_tools],
            )?;
            tx.commit()?;
            Ok(())
        })?;

        self.get_conversation(&new_conv_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::types::ToolRunRecord;

    #[test]
    fn fork_conversation_copies_prefix_and_tool_runs() {
        let db = BrainDb::open_in_memory().unwrap();
        let ws = db.add_or_get_workspace("ws", "/tmp/ws-fork", None, false).unwrap();
        let conv = db.create_conversation(&ws.id, "Main thread", Some("gpt-4o")).unwrap();

        let m1 = db.append_message(&conv.id, "user", "first", None, None, None, None, None, None, "complete").unwrap();
        let m2 = db.append_message(&conv.id, "assistant", "reply 1", Some("thought"), None, None, None, None, None, "complete").unwrap();
        let m3 = db.append_message(&conv.id, "user", "second", None, None, None, None, None, None, "complete").unwrap();
        let m4 = db.append_message(&conv.id, "assistant", "reply 2", None, None, None, None, None, None, "complete").unwrap();

        db.insert_tool_run(&ToolRunRecord {
            id: "tr-1".into(),
            conversation_id: conv.id.clone(),
            message_id: m2.id.clone(),
            provider_call_id: "call-1".into(),
            call_index: 0,
            tool_name: "read_file".into(),
            tool_summary: "Read".into(),
            args_json: "{}".into(),
            result_json: Some("{\"ok\":true}".into()),
            gate_decision: "allowed".into(),
            status: "succeeded".into(),
            duration_ms: Some(12),
            created_at: Utc::now().to_rfc3339(),
        }).unwrap();
        db.insert_tool_run(&ToolRunRecord {
            id: "tr-2".into(),
            conversation_id: conv.id.clone(),
            message_id: m4.id.clone(),
            provider_call_id: "call-2".into(),
            call_index: 0,
            tool_name: "run_command".into(),
            tool_summary: "Run".into(),
            args_json: "{}".into(),
            result_json: None,
            gate_decision: "allowed".into(),
            status: "succeeded".into(),
            duration_ms: Some(5),
            created_at: Utc::now().to_rfc3339(),
        }).unwrap();

        let forked = db.fork_conversation(&conv.id, &m2.id).unwrap();
        assert_eq!(forked.title, "Main thread (fork)");
        assert_eq!(forked.workspace_id, ws.id);
        assert_eq!(forked.turn_count, 1);
        assert_eq!(forked.tool_call_count, 1);

        let msgs = db.list_messages(&forked.id, None).unwrap();
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].content, m1.content);
        assert_eq!(msgs[1].content, m2.content);
        assert_ne!(msgs[0].id, m1.id);
        assert_ne!(msgs[1].id, m2.id);

        let tools = db.list_tool_runs(&forked.id).unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].message_id, msgs[1].id);
        assert_ne!(tools[0].id, "tr-1");
        assert!(db.fork_conversation(&conv.id, "missing-id").is_err());
        assert_eq!(m3.seq, 3);
    }
}
