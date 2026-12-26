use std::collections::HashMap;

use chrono::Utc;
use rusqlite::params;

use crate::brain::db::BrainDb;
use crate::brain::repo_chat::{map_conversation, CONV_COLS};
use crate::brain::types::{ConversationRecord, WorkspaceConversationsGroup};
use crate::error::{CoreError, CoreResult};

impl BrainDb {
    /// Soft-archives a conversation by setting `archived_at`.
    /// Files on disk remain intact; it is hidden from active list queries.
    pub fn archive_conversation(&self, conv_id: &str) -> CoreResult<()> {
        self.with_conn(|conn| {
            let now = Utc::now().to_rfc3339();
            let updated = conn.execute(
                "UPDATE conversations SET archived_at = COALESCE(archived_at, ?2), updated_at = ?2 WHERE id = ?1",
                params![conv_id, now],
            )?;
            if updated == 0 {
                return Err(CoreError::NotFound(format!("conversation {conv_id}")));
            }
            Ok(())
        })
    }

    /// Lists archived conversations grouped by workspace, ordered by most recently archived first.
    pub fn list_archived_workspace_conversations(
        &self,
        query: Option<&str>,
    ) -> CoreResult<Vec<WorkspaceConversationsGroup>> {
        self.with_conn(|conn| {
            let q = query.map(str::trim).filter(|s| !s.is_empty());
            let records: Vec<ConversationRecord> = if let Some(pattern) = q {
                let like = format!("%{pattern}%");
                let sql = format!(
                    "SELECT {CONV_COLS} FROM conversations WHERE archived_at IS NOT NULL AND title LIKE ?1 ORDER BY archived_at DESC"
                );
                let mut stmt = conn.prepare(&sql)?;
                let rows = stmt.query_map(params![like], map_conversation)?;
                rows.collect::<Result<Vec<_>, _>>()?
            } else {
                let sql = format!(
                    "SELECT {CONV_COLS} FROM conversations WHERE archived_at IS NOT NULL ORDER BY archived_at DESC"
                );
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

    /// Restores an archived conversation by exact ID match.
    pub fn recall_archived_conversation(&self, conv_id: &str) -> CoreResult<ConversationRecord> {
        let trimmed = conv_id.trim();
        if trimmed.is_empty() {
            return Err(CoreError::Validation("conversation ID is required".into()));
        }
        self.with_conn(|conn| {
            let now = Utc::now().to_rfc3339();
            let updated = conn.execute(
                "UPDATE conversations SET archived_at = NULL, updated_at = ?2 WHERE id = ?1 AND archived_at IS NOT NULL",
                params![trimmed, now],
            )?;
            if updated == 0 {
                return Err(CoreError::NotFound(format!(
                    "archived conversation {trimmed}"
                )));
            }
            Ok(())
        })?;
        self.get_conversation(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_and_recall_conversation_by_exact_id() {
        let db = BrainDb::open_in_memory().unwrap();
        let ws = db.add_or_get_workspace("ws", "/tmp/ws-arch", None, false).unwrap();
        let conv = db.create_conversation(&ws.id, "Keep me", None).unwrap();

        assert_eq!(db.list_conversations(&ws.id, None).unwrap().len(), 1);
        assert!(db.list_archived_workspace_conversations(None).unwrap().is_empty());

        db.archive_conversation(&conv.id).unwrap();
        assert!(db.list_conversations(&ws.id, None).unwrap().is_empty());
        assert!(db.list_all_workspace_conversations(None).unwrap().is_empty());
        assert!(db.recall_archived_conversation("wrong-id").is_err());

        let archived = db.list_archived_workspace_conversations(None).unwrap();
        assert_eq!(archived.len(), 1);
        assert_eq!(archived[0].workspace_id, ws.id);
        assert_eq!(archived[0].conversations[0].id, conv.id);
        assert_eq!(
            db.list_archived_workspace_conversations(Some("Keep")).unwrap().len(),
            1
        );
        assert!(db.list_archived_workspace_conversations(Some("NoMatch")).unwrap().is_empty());

        let restored = db.recall_archived_conversation(&conv.id).unwrap();
        assert_eq!(restored.id, conv.id);
        assert_eq!(db.list_conversations(&ws.id, None).unwrap().len(), 1);
        assert!(db.list_archived_workspace_conversations(None).unwrap().is_empty());
        assert!(db.recall_archived_conversation(&conv.id).is_err());
    }
}
