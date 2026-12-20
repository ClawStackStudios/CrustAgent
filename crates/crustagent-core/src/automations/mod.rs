pub mod cron;

use chrono::Utc;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::automations::cron::{cadence_to_cron, compute_next_run_at};
use crate::brain::db::BrainDb;
use crate::error::{CoreError, CoreResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationRecord {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub prompt: String,
    pub model_id: Option<String>,
    pub conversation_mode: String,
    pub target_conversation_id: Option<String>,
    pub cadence: String,
    pub time_hhmm: String,
    pub cron_expr: Option<String>,
    pub enabled: bool,
    pub last_run_at: Option<String>,
    pub next_run_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationRunRecord {
    pub id: String,
    pub automation_id: String,
    pub conversation_id: Option<String>,
    pub status: String,
    pub summary: Option<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateAutomationInput {
    pub workspace_id: String,
    pub name: String,
    pub prompt: String,
    pub model_id: Option<String>,
    pub conversation_mode: Option<String>,
    pub target_conversation_id: Option<String>,
    pub cadence: String,
    pub time_hhmm: Option<String>,
    pub cron_expr: Option<String>,
    pub enabled: Option<bool>,
}

fn map_automation(row: &rusqlite::Row<'_>) -> rusqlite::Result<AutomationRecord> {
    Ok(AutomationRecord {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        name: row.get(2)?,
        prompt: row.get(3)?,
        model_id: row.get(4)?,
        conversation_mode: row.get(5)?,
        target_conversation_id: row.get(6)?,
        cadence: row.get(7)?,
        time_hhmm: row.get(8)?,
        cron_expr: row.get(9)?,
        enabled: row.get::<_, i64>(10)? != 0,
        last_run_at: row.get(11)?,
        next_run_at: row.get(12)?,
        created_at: row.get(13)?,
        updated_at: row.get(14)?,
    })
}

const SELECT_AUTO_COLS: &str = "id, workspace_id, name, prompt, model_id, conversation_mode, target_conversation_id, cadence, time_hhmm, cron_expr, enabled, last_run_at, next_run_at, created_at, updated_at";

impl BrainDb {
    pub fn list_automations(&self, workspace_id: Option<&str>) -> CoreResult<Vec<AutomationRecord>> {
        self.with_conn(|conn| {
            let mut out = Vec::new();
            if let Some(ws) = workspace_id {
                let sql = format!("SELECT {SELECT_AUTO_COLS} FROM automations WHERE workspace_id = ?1 ORDER BY created_at DESC");
                let mut stmt = conn.prepare(&sql)?;
                let rows = stmt.query_map(params![ws], map_automation)?;
                for r in rows {
                    out.push(r?);
                }
            } else {
                let sql = format!("SELECT {SELECT_AUTO_COLS} FROM automations ORDER BY created_at DESC");
                let mut stmt = conn.prepare(&sql)?;
                let rows = stmt.query_map([], map_automation)?;
                for r in rows {
                    out.push(r?);
                }
            }
            Ok(out)
        })
    }

    pub fn get_automation(&self, id: &str) -> CoreResult<AutomationRecord> {
        self.with_conn(|conn| {
            let sql = format!("SELECT {SELECT_AUTO_COLS} FROM automations WHERE id = ?1");
            conn.query_row(&sql, params![id], map_automation)
                .map_err(|_| CoreError::NotFound(format!("automation '{id}'")))
        })
    }

    pub fn create_automation(&self, input: &CreateAutomationInput) -> CoreResult<AutomationRecord> {
        let name = input.name.trim();
        let prompt = input.prompt.trim();
        if name.is_empty() || prompt.is_empty() {
            return Err(CoreError::Validation("automation name and instructions are required".into()));
        }
        let conv_mode = input.conversation_mode.as_deref().unwrap_or("same");
        if conv_mode != "same" && conv_mode != "new" {
            return Err(CoreError::Validation("conversation_mode must be 'same' or 'new'".into()));
        }
        let time_hhmm = input.time_hhmm.as_deref().unwrap_or("09:00");
        let canonical_cron = cadence_to_cron(&input.cadence, time_hhmm, input.cron_expr.as_deref())?;
        let now = Utc::now();
        let next_run = compute_next_run_at(&input.cadence, time_hhmm, Some(&canonical_cron), now)?;
        let id = Uuid::new_v4().to_string();
        let now_str = now.to_rfc3339();
        let enabled = input.enabled.unwrap_or(true);

        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO automations (id, workspace_id, name, prompt, model_id, conversation_mode, target_conversation_id, cadence, time_hhmm, cron_expr, enabled, last_run_at, next_run_at, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, NULL, ?12, ?13, ?13)",
                params![
                    id, input.workspace_id, name, prompt, input.model_id,
                    conv_mode, input.target_conversation_id, input.cadence,
                    time_hhmm, canonical_cron, enabled as i64, next_run, now_str
                ],
            )?;
            Ok(())
        })?;
        self.get_automation(&id)
    }

    pub fn set_automation_enabled(&self, id: &str, enabled: bool) -> CoreResult<AutomationRecord> {
        let existing = self.get_automation(id)?;
        let now = Utc::now();
        let next_run = if enabled {
            Some(compute_next_run_at(
                &existing.cadence,
                &existing.time_hhmm,
                existing.cron_expr.as_deref(),
                now,
            )?)
        } else {
            existing.next_run_at
        };
        let now_str = now.to_rfc3339();
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE automations SET enabled = ?1, next_run_at = ?2, updated_at = ?3 WHERE id = ?4",
                params![enabled as i64, next_run, now_str, id],
            )?;
            Ok(())
        })?;
        self.get_automation(id)
    }

    pub fn delete_automation(&self, id: &str) -> CoreResult<bool> {
        self.with_conn(|conn| {
            let n = conn.execute("DELETE FROM automations WHERE id = ?1", params![id])?;
            Ok(n > 0)
        })
    }

    pub fn list_due_automations_now(&self) -> CoreResult<Vec<AutomationRecord>> {
        self.list_due_automations(&Utc::now().to_rfc3339())
    }

    pub fn list_due_automations(&self, now_rfc3339: &str) -> CoreResult<Vec<AutomationRecord>> {
        self.with_conn(|conn| {
            let sql = format!("SELECT {SELECT_AUTO_COLS} FROM automations WHERE enabled = 1 AND next_run_at IS NOT NULL AND next_run_at <= ?1");
            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(params![now_rfc3339], map_automation)?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r?);
            }
            Ok(out)
        })
    }

    pub fn mark_automation_triggered(
        &self,
        auto: &AutomationRecord,
        target_conv_id: Option<&str>,
    ) -> CoreResult<()> {
        let now = Utc::now();
        let next_run = compute_next_run_at(
            &auto.cadence,
            &auto.time_hhmm,
            auto.cron_expr.as_deref(),
            now,
        )?;
        let now_str = now.to_rfc3339();
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE automations SET last_run_at = ?1, next_run_at = ?2, target_conversation_id = COALESCE(?3, target_conversation_id), updated_at = ?1 WHERE id = ?4",
                params![now_str, next_run, target_conv_id, auto.id],
            )?;
            Ok(())
        })
    }

    pub fn record_automation_run(
        &self,
        automation_id: &str,
        conversation_id: Option<&str>,
        status: &str,
        summary: Option<&str>,
    ) -> CoreResult<AutomationRunRecord> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let finished = if status == "running" { None } else { Some(now.clone()) };
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO automation_runs (id, automation_id, conversation_id, status, summary, started_at, finished_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![id, automation_id, conversation_id, status, summary, now, finished],
            )?;
            Ok(())
        })?;
        Ok(AutomationRunRecord {
            id,
            automation_id: automation_id.to_string(),
            conversation_id: conversation_id.map(str::to_string),
            status: status.to_string(),
            summary: summary.map(str::to_string),
            started_at: now,
            finished_at: finished,
        })
    }

    pub fn list_automation_runs(&self, automation_id: &str, limit: usize) -> CoreResult<Vec<AutomationRunRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, automation_id, conversation_id, status, summary, started_at, finished_at
                 FROM automation_runs WHERE automation_id = ?1 ORDER BY started_at DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![automation_id, limit as i64], |r| {
                Ok(AutomationRunRecord {
                    id: r.get(0)?,
                    automation_id: r.get(1)?,
                    conversation_id: r.get(2)?,
                    status: r.get(3)?,
                    summary: r.get(4)?,
                    started_at: r.get(5)?,
                    finished_at: r.get(6)?,
                })
            })?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r?);
            }
            Ok(out)
        })
    }

    pub fn recover_interrupted_automation_runs(&self) -> CoreResult<usize> {
        let now = Utc::now().to_rfc3339();
        self.with_conn(|conn| {
            let n = conn.execute(
                "UPDATE automation_runs SET status = 'failed', summary = 'Interrupted on app shutdown', finished_at = ?1 WHERE status = 'running'",
                params![now],
            )?;
            Ok(n)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn automation_crud_persists_armed_state_and_runs() {
        let tmp = TempDir::new().unwrap();
        let db = BrainDb::open_file(&tmp.path().join("test.db")).unwrap();
        let ws = db
            .add_or_get_workspace("demo", tmp.path().to_str().unwrap(), None, false)
            .unwrap();

        let created = db
            .create_automation(&CreateAutomationInput {
                workspace_id: ws.id.clone(),
                name: "Morning brief".into(),
                prompt: "Summarize git changes".into(),
                model_id: None,
                conversation_mode: Some("new".into()),
                target_conversation_id: None,
                cadence: "daily".into(),
                time_hhmm: Some("09:00".into()),
                cron_expr: None,
                enabled: Some(true),
            })
            .unwrap();
        assert!(created.enabled);
        assert!(created.next_run_at.is_some());

        let paused = db.set_automation_enabled(&created.id, false).unwrap();
        assert!(!paused.enabled);
        let run = db.record_automation_run(&created.id, None, "succeeded", Some("ok")).unwrap();
        assert_eq!(run.status, "succeeded");
        assert_eq!(db.list_automation_runs(&created.id, 10).unwrap().len(), 1);
        assert!(db.delete_automation(&created.id).unwrap());
    }
}
