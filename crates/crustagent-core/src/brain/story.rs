use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex as StdMutex};

use chrono::Utc;
use rusqlite::params;
use tokio::sync::Mutex as AsyncMutex;
use uuid::Uuid;

use crate::brain::db::BrainDb;
use crate::brain::story_markdown::{
    pack_entries_for_prompt, parse_marked_entries, render_markdown, sanitize_entry_text,
    sha256_hex,
};
use crate::brain::types::{BrainEntryRecord, BrainEntryStatus, BrainTier};
use crate::brain::{ensure_real_dir, write_file_0600, BrainPaths};
use crate::error::{CoreError, CoreResult};
use crate::security::redactor::Redactor;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BrainTarget {
    GlobalPromoted,
    ProjectStory(String),
}

impl BrainTarget {
    pub fn key(&self) -> String {
        match self {
            Self::GlobalPromoted => "global:promoted".to_string(),
            Self::ProjectStory(ws) => format!("project:{ws}"),
        }
    }
}

#[derive(Clone, Default)]
pub struct BrainLockRegistry {
    locks: Arc<StdMutex<HashMap<BrainTarget, Arc<AsyncMutex<()>>>>>,
}

impl BrainLockRegistry {
    pub fn lock_for(&self, target: &BrainTarget) -> Arc<AsyncMutex<()>> {
        let mut map = self
            .locks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.entry(target.clone())
            .or_insert_with(|| Arc::new(AsyncMutex::new(())))
            .clone()
    }
}

#[derive(Debug, Clone)]
pub struct ReflectUpdate {
    pub id: String,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub status: Option<BrainEntryStatus>,
}

#[derive(Clone)]
pub struct BrainService {
    db: BrainDb,
    paths: BrainPaths,
    locks: BrainLockRegistry,
    redactor: Arc<Redactor>,
}

impl BrainService {
    pub fn new(db: BrainDb, paths: BrainPaths, redactor: Arc<Redactor>) -> Self {
        Self {
            db,
            paths,
            locks: BrainLockRegistry::default(),
            redactor,
        }
    }

    pub fn db(&self) -> &BrainDb {
        &self.db
    }

    pub fn paths(&self) -> &BrainPaths {
        &self.paths
    }

    pub fn short_id(tier: BrainTier) -> String {
        let prefix = match tier {
            BrainTier::Story => "st_",
            BrainTier::Promoted => "pr_",
        };
        let raw = Uuid::new_v4().simple().to_string();
        format!("{prefix}{}", &raw[..10])
    }

    fn target_file_path(&self, target: &BrainTarget) -> PathBuf {
        match target {
            BrainTarget::GlobalPromoted => self.paths.global_promoted_path(),
            BrainTarget::ProjectStory(ws) => self.paths.project_story_path(ws),
        }
    }

    /// Pre-flight sync: `dirty == 1` re-renders from SQLite (preventing hard-delete resurrection
    /// after crash); `dirty == 0 && disk_hash != last_hash` reconciles external `.md` edits.
    async fn preflight_sync_locked(&self, target: &BrainTarget) -> CoreResult<()> {
        let key = target.key();
        let path = self.target_file_path(target);
        let state = self.db.get_brain_file_state(&key)?;

        if let Some(st) = &state {
            if st.dirty {
                self.render_target_locked(target)?;
                return Ok(());
            }
            if path.exists() {
                let disk_bytes = fs::read(&path)?;
                if sha256_hex(&disk_bytes) != st.last_hash {
                    let disk_text = String::from_utf8_lossy(&disk_bytes).into_owned();
                    self.reconcile_external_markdown(target, &disk_text)?;
                    self.render_target_locked(target)?;
                }
            } else {
                self.render_target_locked(target)?;
            }
        } else {
            self.render_target_locked(target)?;
        }
        Ok(())
    }

    fn render_target_locked(&self, target: &BrainTarget) -> CoreResult<String> {
        let (tier, ws_id, header) = match target {
            BrainTarget::GlobalPromoted => (
                BrainTier::Promoted,
                None,
                "# Global Promoted Memory\n<!-- crustagent:managed tier=promoted -->\n".to_string(),
            ),
            BrainTarget::ProjectStory(ws) => {
                let ws_name = self
                    .db
                    .get_workspace(ws)
                    .map(|w| w.name)
                    .unwrap_or_else(|_| ws.clone());
                ensure_real_dir(&self.paths.project_dir(ws))?;
                (
                    BrainTier::Story,
                    Some(ws.as_str()),
                    format!(
                        "# Project Story — {ws_name}\n<!-- crustagent:managed tier=story workspace={ws} -->\n"
                    ),
                )
            }
        };

        let entries = self.db.list_brain_entries(tier, ws_id)?;
        let rendered = render_markdown(&header, &entries);
        let dest = self.target_file_path(target);
        if let Some(parent) = dest.parent() {
            ensure_real_dir(parent)?;
        }

        let tmp = dest.with_file_name(format!(".tmp.{}", Uuid::new_v4().simple()));
        write_file_0600(&tmp, rendered.as_bytes())?;
        fs::rename(&tmp, &dest)?;

        let hash = sha256_hex(rendered.as_bytes());
        self.db.set_brain_file_state(&target.key(), false, &hash)?;
        Ok(rendered)
    }

    fn reconcile_external_markdown(&self, target: &BrainTarget, disk_text: &str) -> CoreResult<()> {
        let (tier, ws_id) = match target {
            BrainTarget::GlobalPromoted => (BrainTier::Promoted, None),
            BrainTarget::ProjectStory(ws) => (BrainTier::Story, Some(ws.as_str())),
        };
        let parsed = parse_marked_entries(disk_text);
        if parsed.is_empty() {
            return Ok(());
        }
        let now = Utc::now().to_rfc3339();
        self.db.with_conn(|conn| {
            let tx = conn.transaction()?;
            for (id, status, summary, body) in parsed {
                let clean_summary = self.redactor.redact(summary.trim());
                let clean_body = self.redactor.redact(body.trim());
                let exists: i64 = tx.query_row(
                    "SELECT COUNT(1) FROM brain_entries WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )?;
                if exists > 0 {
                    tx.execute(
                        "UPDATE brain_entries SET summary = ?2, content = ?3, status = ?4, updated_at = ?5 WHERE id = ?1",
                        params![id, clean_summary, clean_body, status.as_str(), now],
                    )?;
                } else {
                    tx.execute(
                        "INSERT INTO brain_entries (id, tier, workspace_id, status, summary, content, created_at, updated_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                        params![id, tier.as_str(), ws_id, status.as_str(), clean_summary, clean_body, now],
                    )?;
                }
            }
            tx.commit()?;
            Ok(())
        })
    }

    pub async fn append_story(
        &self,
        workspace_id: &str,
        conversation_id: Option<&str>,
        summary: &str,
        content: &str,
        status: BrainEntryStatus,
        artifact_refs: &[String],
    ) -> CoreResult<BrainEntryRecord> {
        let target = BrainTarget::ProjectStory(workspace_id.to_string());
        let lock = self.locks.lock_for(&target);
        let _guard = lock.lock().await;
        self.preflight_sync_locked(&target).await?;

        let id = Self::short_id(BrainTier::Story);
        let clean_summary = sanitize_entry_text(&self.redactor.redact(summary.trim()));
        let clean_content = sanitize_entry_text(&self.redactor.redact(content.trim()));
        if clean_summary.is_empty() || clean_content.is_empty() {
            return Err(CoreError::Validation(
                "summary and content must be non-empty".into(),
            ));
        }
        let clean_refs: Vec<String> = artifact_refs
            .iter()
            .map(|r| r.trim().to_string())
            .filter(|r| !r.is_empty())
            .collect();
        let refs_json = serde_json::to_string(&clean_refs)?;
        let now = Utc::now().to_rfc3339();
        let verified_at = (status == BrainEntryStatus::Verified).then(|| now.clone());
        let key = target.key();

        let rec = self.db.with_conn(|conn| {
            let tx = conn.transaction()?;
            tx.execute(
                "INSERT INTO brain_entries (
                    id, tier, workspace_id, conversation_id, status, summary, content,
                    artifact_refs_json, created_at, updated_at, last_verified_at
                 ) VALUES (?1, 'story', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9)",
                params![
                    id,
                    workspace_id,
                    conversation_id,
                    status.as_str(),
                    clean_summary,
                    clean_content,
                    refs_json,
                    now,
                    verified_at
                ],
            )?;
            mark_dirty_tx(&tx, &key, &now)?;
            tx.commit()?;
            Ok(BrainEntryRecord {
                id,
                tier: BrainTier::Story,
                workspace_id: Some(workspace_id.to_string()),
                conversation_id: conversation_id.map(str::to_string),
                status,
                summary: clean_summary,
                content: clean_content,
                source_project: None,
                source_entry_id: None,
                artifact_refs: clean_refs,
                created_at: now.clone(),
                updated_at: now,
                last_verified_at: verified_at,
            })
        })?;

        self.render_target_locked(&target)?;

        // Also append the timestamped entry into the active session's `brain/<conv-id>/story.md`
        if let Some(conv_id) = conversation_id {
            if let (Ok(ws), Ok(conv)) = (
                self.db.get_workspace(workspace_id),
                self.db.get_conversation(conv_id),
            ) {
                let line = crate::brain::story_markdown::format_prompt_entry(&rec);
                let _ = crate::brain::session_story::append_trajectory_line(
                    &self.paths,
                    conv_id,
                    &ws.name,
                    &conv.created_at,
                    &line,
                );
            }
        }

        Ok(rec)
    }

    pub async fn reflect_story(
        &self,
        workspace_id: &str,
        updates: &[ReflectUpdate],
    ) -> CoreResult<Vec<BrainEntryRecord>> {
        let target = BrainTarget::ProjectStory(workspace_id.to_string());
        let lock = self.locks.lock_for(&target);
        let _guard = lock.lock().await;
        self.preflight_sync_locked(&target).await?;

        if !updates.is_empty() {
            let now = Utc::now().to_rfc3339();
            let key = target.key();
            self.db.with_conn(|conn| {
                let tx = conn.transaction()?;
                for u in updates {
                    let clean_sum = u.summary.as_deref().map(|s| sanitize_entry_text(&self.redactor.redact(s.trim())));
                    let clean_body = u.content.as_deref().map(|s| sanitize_entry_text(&self.redactor.redact(s.trim())));
                    let new_status = u.status.map(|s| s.as_str());
                    let verified_stamp = (u.status == Some(BrainEntryStatus::Verified)).then(|| now.clone());

                    let affected = tx.execute(
                        "UPDATE brain_entries
                         SET summary = COALESCE(?3, summary),
                             content = COALESCE(?4, content),
                             status = COALESCE(?5, status),
                             last_verified_at = COALESCE(?6, last_verified_at),
                             updated_at = ?7
                         WHERE id = ?1 AND tier = 'story' AND workspace_id = ?2",
                        params![u.id, workspace_id, clean_sum, clean_body, new_status, verified_stamp, now],
                    )?;
                    if affected == 0 {
                        return Err(CoreError::NotFound(format!(
                            "story entry '{}' in workspace '{}'",
                            u.id, workspace_id
                        )));
                    }
                }
                mark_dirty_tx(&tx, &key, &now)?;
                tx.commit()?;
                Ok(())
            })?;
            self.render_target_locked(&target)?;
        }

        self.db.list_brain_entries(BrainTier::Story, Some(workspace_id))
    }

    pub async fn promote_entry(
        &self,
        source_project: Option<&str>,
        source_entry_id: Option<&str>,
        existing_promoted_id: Option<&str>,
        summary: &str,
        content: &str,
    ) -> CoreResult<BrainEntryRecord> {
        let target = BrainTarget::GlobalPromoted;
        let lock = self.locks.lock_for(&target);
        let _guard = lock.lock().await;
        self.preflight_sync_locked(&target).await?;

        let clean_summary = sanitize_entry_text(&self.redactor.redact(summary.trim()));
        let clean_content = sanitize_entry_text(&self.redactor.redact(content.trim()));
        if clean_summary.is_empty() || clean_content.is_empty() {
            return Err(CoreError::Validation(
                "promoted summary and content must be non-empty".into(),
            ));
        }
        let now = Utc::now().to_rfc3339();
        let key = target.key();

        let rec = self.db.with_conn(|conn| {
            let tx = conn.transaction()?;
            let id = if let Some(pid) = existing_promoted_id {
                let n = tx.execute(
                    "UPDATE brain_entries
                     SET summary = ?2, content = ?3, status = 'verified', last_verified_at = ?4, updated_at = ?4
                     WHERE id = ?1 AND tier = 'promoted' AND workspace_id IS NULL",
                    params![pid, clean_summary, clean_content, now],
                )?;
                if n == 0 {
                    return Err(CoreError::NotFound(format!("promoted entry '{pid}'")));
                }
                pid.to_string()
            } else {
                let new_id = Self::short_id(BrainTier::Promoted);
                tx.execute(
                    "INSERT INTO brain_entries (
                        id, tier, workspace_id, status, summary, content, source_project,
                        source_entry_id, created_at, updated_at, last_verified_at
                     ) VALUES (?1, 'promoted', NULL, 'verified', ?2, ?3, ?4, ?5, ?6, ?6, ?6)",
                    params![new_id, clean_summary, clean_content, source_project, source_entry_id, now],
                )?;
                new_id
            };
            mark_dirty_tx(&tx, &key, &now)?;
            tx.commit()?;
            Ok(BrainEntryRecord {
                id,
                tier: BrainTier::Promoted,
                workspace_id: None,
                conversation_id: None,
                status: BrainEntryStatus::Verified,
                summary: clean_summary,
                content: clean_content,
                source_project: source_project.map(str::to_string),
                source_entry_id: source_entry_id.map(str::to_string),
                artifact_refs: Vec::new(),
                created_at: now.clone(),
                updated_at: now.clone(),
                last_verified_at: Some(now),
            })
        })?;

        self.render_target_locked(&target)?;
        Ok(rec)
    }

    /// Genuine HARD DELETE: permanently removes row from SQLite (secure_delete=ON)
    /// and atomically re-renders target Markdown so zero stale text remains.
    pub async fn forget_entry(
        &self,
        tier: BrainTier,
        workspace_id: Option<&str>,
        entry_id: &str,
    ) -> CoreResult<()> {
        let target = match tier {
            BrainTier::Promoted => BrainTarget::GlobalPromoted,
            BrainTier::Story => {
                let ws = workspace_id.ok_or_else(|| {
                    CoreError::Validation("workspace_id required to forget a story entry".into())
                })?;
                BrainTarget::ProjectStory(ws.to_string())
            }
        };
        let lock = self.locks.lock_for(&target);
        let _guard = lock.lock().await;
        self.preflight_sync_locked(&target).await?;

        let now = Utc::now().to_rfc3339();
        let key = target.key();

        self.db.with_conn(|conn| {
            let tx = conn.transaction()?;
            let affected = match tier {
                BrainTier::Story => tx.execute(
                    "DELETE FROM brain_entries WHERE id = ?1 AND tier = 'story' AND workspace_id = ?2",
                    params![entry_id, workspace_id.unwrap_or_default()],
                )?,
                BrainTier::Promoted => tx.execute(
                    "DELETE FROM brain_entries WHERE id = ?1 AND tier = 'promoted' AND workspace_id IS NULL",
                    params![entry_id],
                )?,
            };
            if affected == 0 {
                return Err(CoreError::NotFound(format!("brain entry '{entry_id}'")));
            }
            mark_dirty_tx(&tx, &key, &now)?;
            tx.commit()?;
            Ok(())
        })?;

        self.render_target_locked(&target)?;
        Ok(())
    }

    pub async fn read_markdown(&self, target: &BrainTarget) -> CoreResult<String> {
        let lock = self.locks.lock_for(target);
        let _guard = lock.lock().await;
        self.preflight_sync_locked(target).await?;
        let path = self.target_file_path(target);
        if path.exists() {
            Ok(fs::read_to_string(path)?)
        } else {
            self.render_target_locked(target)
        }
    }

    pub async fn format_for_prompt(
        &self,
        workspace_id: &str,
        model_context_tokens: u64,
    ) -> CoreResult<(String, String)> {
        let promoted_cap = ((model_context_tokens as f64 * 0.05) as usize).clamp(400, 2000);
        let story_cap = ((model_context_tokens as f64 * 0.10) as usize).clamp(800, 4000);

        let promoted_entries = self.db.list_brain_entries(BrainTier::Promoted, None)?;
        let story_entries = self.db.list_brain_entries(BrainTier::Story, Some(workspace_id))?;

        Ok((
            pack_entries_for_prompt(&promoted_entries, promoted_cap, false),
            pack_entries_for_prompt(&story_entries, story_cap, true),
        ))
    }
}

fn mark_dirty_tx(tx: &rusqlite::Transaction<'_>, key: &str, now: &str) -> CoreResult<()> {
    tx.execute(
        "INSERT INTO brain_file_state (target_key, dirty, last_hash, rendered_at)
         VALUES (?1, 1, '', ?2)
         ON CONFLICT(target_key) DO UPDATE SET dirty = 1",
        params![key, now],
    )?;
    Ok(())
}
