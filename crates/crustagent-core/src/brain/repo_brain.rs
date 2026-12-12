use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

use crate::brain::db::BrainDb;
use crate::brain::types::{
    ArtifactKind, ArtifactRecord, BrainEntryRecord, BrainEntryStatus, BrainFileStateRecord,
    BrainTier, CustomNudgeRecord, NudgeCadenceType, WorkspaceArtifactSummary,
};
use crate::error::{CoreError, CoreResult};

impl BrainDb {
    // ── Artifacts ────────────────────────────────────────────────────────────

    /// Upsert artifact by `(conversation_id, filename COLLATE NOCASE)`.
    /// Returns `(record, created: bool)`.
    pub fn upsert_artifact(
        &self,
        conv_id: &str,
        filename: &str,
        title: &str,
        summary: &str,
        relative_path: &str,
    ) -> CoreResult<(ArtifactRecord, bool)> {
        self.upsert_artifact_with_kind(
            conv_id,
            filename,
            title,
            summary,
            relative_path,
            ArtifactKind::General,
            false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn upsert_artifact_with_kind(
        &self,
        conv_id: &str,
        filename: &str,
        title: &str,
        summary: &str,
        relative_path: &str,
        artifact_kind: ArtifactKind,
        push_to_user: bool,
    ) -> CoreResult<(ArtifactRecord, bool)> {
        self.with_conn(|conn| {
            let now = Utc::now().to_rfc3339();
            let existing: Option<ArtifactRecord> = conn
                .query_row(
                    "SELECT id, conversation_id, filename, title, summary, relative_path, artifact_kind, push_to_user, created_at, updated_at
                     FROM artifacts WHERE conversation_id = ?1 AND filename = ?2 COLLATE NOCASE",
                    params![conv_id, filename],
                    map_artifact,
                )
                .optional()?;

            if let Some(mut art) = existing {
                conn.execute(
                    "UPDATE artifacts SET filename = ?2, title = ?3, summary = ?4, relative_path = ?5, artifact_kind = ?6, push_to_user = ?7, updated_at = ?8 WHERE id = ?1",
                    params![art.id, filename, title, summary, relative_path, artifact_kind.as_str(), push_to_user as i64, now],
                )?;
                art.filename = filename.to_string();
                art.title = title.to_string();
                art.summary = summary.to_string();
                art.relative_path = relative_path.to_string();
                art.artifact_kind = artifact_kind;
                art.push_to_user = push_to_user;
                art.updated_at = now;
                return Ok((art, false));
            }

            let id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO artifacts (id, conversation_id, filename, title, summary, relative_path, artifact_kind, push_to_user, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![id, conv_id, filename, title, summary, relative_path, artifact_kind.as_str(), push_to_user as i64, now, now],
            )?;
            Ok((
                ArtifactRecord {
                    id,
                    conversation_id: conv_id.to_string(),
                    filename: filename.to_string(),
                    title: title.to_string(),
                    summary: summary.to_string(),
                    relative_path: relative_path.to_string(),
                    artifact_kind,
                    push_to_user,
                    created_at: now.clone(),
                    updated_at: now,
                },
                true,
            ))
        })
    }

    pub fn list_artifacts(&self, conv_id: &str) -> CoreResult<Vec<ArtifactRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, conversation_id, filename, title, summary, relative_path, artifact_kind, push_to_user, created_at, updated_at
                 FROM artifacts WHERE conversation_id = ?1 ORDER BY updated_at DESC",
            )?;
            let rows = stmt.query_map(params![conv_id], map_artifact)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn get_artifact(&self, conv_id: &str, artifact_id: &str) -> CoreResult<ArtifactRecord> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, conversation_id, filename, title, summary, relative_path, artifact_kind, push_to_user, created_at, updated_at
                 FROM artifacts WHERE conversation_id = ?1 AND id = ?2",
                params![conv_id, artifact_id],
                map_artifact,
            )
            .optional()?
            .ok_or_else(|| CoreError::NotFound(format!("artifact {artifact_id}")))
        })
    }

    pub fn get_artifact_by_filename(
        &self,
        conv_id: &str,
        filename: &str,
    ) -> CoreResult<ArtifactRecord> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, conversation_id, filename, title, summary, relative_path, artifact_kind, push_to_user, created_at, updated_at
                 FROM artifacts WHERE conversation_id = ?1 AND filename = ?2 COLLATE NOCASE",
                params![conv_id, filename],
                map_artifact,
            )
            .optional()?
            .ok_or_else(|| CoreError::NotFound(format!("artifact '{filename}' in conversation {conv_id}")))
        })
    }

    pub fn list_workspace_artifacts(
        &self,
        workspace_id: &str,
        limit: usize,
    ) -> CoreResult<Vec<WorkspaceArtifactSummary>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT a.id, a.conversation_id, c.title, a.filename, a.title, a.summary, a.created_at, a.updated_at
                 FROM artifacts a
                 JOIN conversations c ON c.id = a.conversation_id
                 WHERE c.workspace_id = ?1
                 ORDER BY a.updated_at DESC
                 LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![workspace_id, limit as i64], |r| {
                Ok(WorkspaceArtifactSummary {
                    artifact_id: r.get(0)?,
                    conversation_id: r.get(1)?,
                    conversation_title: r.get(2)?,
                    filename: r.get(3)?,
                    title: r.get(4)?,
                    summary: r.get(5)?,
                    created_at: r.get(6)?,
                    updated_at: r.get(7)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    // ── Brain Entries & File State ───────────────────────────────────────────

    pub fn list_brain_entries(
        &self,
        tier: BrainTier,
        workspace_id: Option<&str>,
    ) -> CoreResult<Vec<BrainEntryRecord>> {
        self.with_conn(|conn| match tier {
            BrainTier::Story => {
                let ws_id = workspace_id.ok_or_else(|| {
                    CoreError::Validation("workspace_id required for story tier".into())
                })?;
                let mut stmt = conn.prepare(
                    "SELECT id, tier, workspace_id, conversation_id, status, summary, content,
                            source_project, source_entry_id, artifact_refs_json,
                            created_at, updated_at, last_verified_at
                     FROM brain_entries WHERE tier = 'story' AND workspace_id = ?1
                     ORDER BY updated_at DESC, id ASC",
                )?;
                let rows = stmt.query_map(params![ws_id], map_brain_entry)?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?)
            }
            BrainTier::Promoted => {
                let mut stmt = conn.prepare(
                    "SELECT id, tier, workspace_id, conversation_id, status, summary, content,
                            source_project, source_entry_id, artifact_refs_json,
                            created_at, updated_at, last_verified_at
                     FROM brain_entries WHERE tier = 'promoted' AND workspace_id IS NULL
                     ORDER BY updated_at DESC, id ASC",
                )?;
                let rows = stmt.query_map([], map_brain_entry)?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?)
            }
        })
    }

    pub fn get_brain_file_state(&self, target_key: &str) -> CoreResult<Option<BrainFileStateRecord>> {
        self.with_conn(|conn| {
            Ok(conn
                .query_row(
                    "SELECT target_key, dirty, last_hash, rendered_at FROM brain_file_state WHERE target_key = ?1",
                    params![target_key],
                    |r| {
                        Ok(BrainFileStateRecord {
                            target_key: r.get(0)?,
                            dirty: r.get::<_, i64>(1)? != 0,
                            last_hash: r.get(2)?,
                            rendered_at: r.get(3)?,
                        })
                    },
                )
                .optional()?)
        })
    }

    pub fn set_brain_file_state(
        &self,
        target_key: &str,
        dirty: bool,
        last_hash: &str,
    ) -> CoreResult<()> {
        self.with_conn(|conn| {
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO brain_file_state (target_key, dirty, last_hash, rendered_at)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(target_key) DO UPDATE SET dirty = excluded.dirty, last_hash = excluded.last_hash, rendered_at = excluded.rendered_at",
                params![target_key, dirty as i64, last_hash, now],
            )?;
            Ok(())
        })
    }

    // ── Custom Nudges & Nudge Fire State ─────────────────────────────────────

    pub fn list_custom_nudges(
        &self,
        workspace_id: Option<&str>,
    ) -> CoreResult<Vec<CustomNudgeRecord>> {
        self.with_conn(|conn| {
            let mut stmt = if workspace_id.is_some() {
                conn.prepare(
                    "SELECT id, workspace_id, name, prompt, cadence_type, cadence_value, enabled, created_at
                     FROM custom_nudges WHERE workspace_id IS NULL OR workspace_id = ?1
                     ORDER BY created_at ASC",
                )?
            } else {
                conn.prepare(
                    "SELECT id, workspace_id, name, prompt, cadence_type, cadence_value, enabled, created_at
                     FROM custom_nudges ORDER BY created_at ASC",
                )?
            };
            let rows = if let Some(ws) = workspace_id {
                stmt.query_map(params![ws], map_nudge)?
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                stmt.query_map([], map_nudge)?
                    .collect::<Result<Vec<_>, _>>()?
            };
            Ok(rows)
        })
    }

    pub fn upsert_custom_nudge(
        &self,
        id: Option<&str>,
        workspace_id: Option<&str>,
        name: &str,
        prompt: &str,
        cadence_type: NudgeCadenceType,
        cadence_value: i64,
        enabled: bool,
    ) -> CoreResult<CustomNudgeRecord> {
        if cadence_value < 1 {
            return Err(CoreError::Validation(
                "nudge cadence_value must be >= 1".into(),
            ));
        }
        if prompt.trim().is_empty() || prompt.len() > 2000 {
            return Err(CoreError::Validation(
                "nudge prompt must be 1..=2000 chars".into(),
            ));
        }
        self.with_conn(|conn| {
            let now = Utc::now().to_rfc3339();
            if let Some(existing_id) = id {
                let n = conn.execute(
                    "UPDATE custom_nudges SET workspace_id = ?2, name = ?3, prompt = ?4, cadence_type = ?5, cadence_value = ?6, enabled = ?7 WHERE id = ?1",
                    params![existing_id, workspace_id, name, prompt, cadence_type.as_str(), cadence_value, enabled as i64],
                )?;
                if n > 0 {
                    return Ok(CustomNudgeRecord {
                        id: existing_id.to_string(),
                        workspace_id: workspace_id.map(str::to_string),
                        name: name.to_string(),
                        prompt: prompt.to_string(),
                        cadence_type,
                        cadence_value,
                        enabled,
                        created_at: now,
                    });
                }
            }
            let new_id = Uuid::new_v4().to_string();
            conn.execute(
                "INSERT INTO custom_nudges (id, workspace_id, name, prompt, cadence_type, cadence_value, enabled, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![new_id, workspace_id, name, prompt, cadence_type.as_str(), cadence_value, enabled as i64, now],
            )?;
            Ok(CustomNudgeRecord {
                id: new_id,
                workspace_id: workspace_id.map(str::to_string),
                name: name.to_string(),
                prompt: prompt.to_string(),
                cadence_type,
                cadence_value,
                enabled,
                created_at: now,
            })
        })
    }

    pub fn delete_custom_nudge(&self, id: &str) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM custom_nudges WHERE id = ?1", params![id])?;
            Ok(())
        })
    }

    pub fn get_nudge_last_fired(&self, conv_id: &str, nudge_key: &str) -> CoreResult<i64> {
        self.with_conn(|conn| {
            Ok(conn
                .query_row(
                    "SELECT last_fired_count FROM nudge_fire_state WHERE conversation_id = ?1 AND nudge_key = ?2",
                    params![conv_id, nudge_key],
                    |r| r.get(0),
                )
                .optional()?
                .unwrap_or(0))
        })
    }

    pub fn set_nudge_last_fired(
        &self,
        conv_id: &str,
        nudge_key: &str,
        count: i64,
    ) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO nudge_fire_state (conversation_id, nudge_key, last_fired_count)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(conversation_id, nudge_key) DO UPDATE SET last_fired_count = excluded.last_fired_count",
                params![conv_id, nudge_key, count],
            )?;
            Ok(())
        })
    }
}

fn map_artifact(r: &rusqlite::Row<'_>) -> rusqlite::Result<ArtifactRecord> {
    let kind_raw: String = r.get(6)?;
    Ok(ArtifactRecord {
        id: r.get(0)?,
        conversation_id: r.get(1)?,
        filename: r.get(2)?,
        title: r.get(3)?,
        summary: r.get(4)?,
        relative_path: r.get(5)?,
        artifact_kind: ArtifactKind::parse(&kind_raw).unwrap_or_default(),
        push_to_user: r.get::<_, i64>(7)? != 0,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
    })
}

fn map_brain_entry(r: &rusqlite::Row<'_>) -> rusqlite::Result<BrainEntryRecord> {
    let tier_s: String = r.get(1)?;
    let status_s: String = r.get(4)?;
    let refs_json: String = r.get(9)?;
    let artifact_refs: Vec<String> = serde_json::from_str(&refs_json).unwrap_or_default();
    Ok(BrainEntryRecord {
        id: r.get(0)?,
        tier: BrainTier::parse(&tier_s).unwrap_or(BrainTier::Story),
        workspace_id: r.get(2)?,
        conversation_id: r.get(3)?,
        status: BrainEntryStatus::parse(&status_s).unwrap_or(BrainEntryStatus::Open),
        summary: r.get(5)?,
        content: r.get(6)?,
        source_project: r.get(7)?,
        source_entry_id: r.get(8)?,
        artifact_refs,
        created_at: r.get(10)?,
        updated_at: r.get(11)?,
        last_verified_at: r.get(12)?,
    })
}

fn map_nudge(r: &rusqlite::Row<'_>) -> rusqlite::Result<CustomNudgeRecord> {
    let ct: String = r.get(4)?;
    Ok(CustomNudgeRecord {
        id: r.get(0)?,
        workspace_id: r.get(1)?,
        name: r.get(2)?,
        prompt: r.get(3)?,
        cadence_type: NudgeCadenceType::parse(&ct).unwrap_or(NudgeCadenceType::ToolCalls),
        cadence_value: r.get(5)?,
        enabled: r.get::<_, i64>(6)? != 0,
        created_at: r.get(7)?,
    })
}
