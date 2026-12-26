use chrono::Utc;
use rusqlite::params;

use crate::brain::db::BrainDb;
use crate::brain::types::ConversationRecord;
use crate::error::{CoreError, CoreResult};

impl BrainDb {
    /// Soft-archives a conversation by setting `archived_at`.
    /// Files on disk remain intact; it is hidden from list queries until recalled by exact ID.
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

    /// Restores an archived conversation by exact ID match.
    /// Does not support browsing or listing archived conversations.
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

        db.archive_conversation(&conv.id).unwrap();
        assert!(db.list_conversations(&ws.id, None).unwrap().is_empty());
        assert!(db.list_all_workspace_conversations(None).unwrap().is_empty());
        assert!(db.recall_archived_conversation("wrong-id").is_err());

        let restored = db.recall_archived_conversation(&conv.id).unwrap();
        assert_eq!(restored.id, conv.id);
        assert_eq!(db.list_conversations(&ws.id, None).unwrap().len(), 1);
        assert!(db.recall_archived_conversation(&conv.id).is_err());
    }
}
