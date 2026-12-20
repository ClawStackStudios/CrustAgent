use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::error::{CoreError, CoreResult};

pub const MAX_TASK_OUTPUT_BYTES: usize = 64 * 1024;
pub const MAX_AGENT_TASKS_PER_CONV: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskOwner {
    User,
    Agent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Running,
    Exited,
    Killed,
    TimedOut,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskSnapshot {
    pub task_id: String,
    pub owner: TaskOwner,
    pub workspace_id: String,
    pub conversation_id: Option<String>,
    pub command_preview: String,
    pub status: TaskStatus,
    pub exit_code: Option<i32>,
    pub is_daemon: bool,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub output_tail: String,
}

struct TaskRecord {
    snapshot: TaskSnapshot,
    cancel: CancellationToken,
}

/// Tracks active and recently finished terminal tasks with upfront caller-supplied `task_id`,
/// strict conversation ownership isolation, bounded redacted output buffer, and next-turn
/// completion notifications (avoiding surprise LLM spend when idle).
#[derive(Clone, Default)]
pub struct TaskRegistry {
    tasks: Arc<Mutex<HashMap<String, TaskRecord>>>,
    pending_notifications: Arc<Mutex<HashMap<String, Vec<TaskSnapshot>>>>,
}

impl TaskRegistry {
    pub fn register_task(
        &self,
        task_id: String,
        owner: TaskOwner,
        workspace_id: &str,
        conversation_id: Option<&str>,
        command_preview: String,
        is_daemon: bool,
        cancel: CancellationToken,
    ) -> CoreResult<TaskSnapshot> {
        let mut map = self.tasks.lock().unwrap_or_else(|p| p.into_inner());
        if owner == TaskOwner::Agent {
            let active_for_conv = map
                .values()
                .filter(|r| {
                    r.snapshot.owner == TaskOwner::Agent
                        && r.snapshot.status == TaskStatus::Running
                        && r.snapshot.conversation_id.as_deref() == conversation_id
                })
                .count();
            if active_for_conv >= MAX_AGENT_TASKS_PER_CONV {
                return Err(CoreError::Validation(format!(
                    "conversation already has {MAX_AGENT_TASKS_PER_CONV} running background agent tasks"
                )));
            }
        }
        let snap = TaskSnapshot {
            task_id: task_id.clone(),
            owner,
            workspace_id: workspace_id.to_string(),
            conversation_id: conversation_id.map(str::to_string),
            command_preview,
            status: TaskStatus::Running,
            exit_code: None,
            is_daemon,
            started_at: Utc::now().to_rfc3339(),
            finished_at: None,
            output_tail: String::new(),
        };
        map.insert(
            task_id,
            TaskRecord {
                snapshot: snap.clone(),
                cancel,
            },
        );
        Ok(snap)
    }

    pub fn append_output(&self, task_id: &str, redacted_chunk: &str) {
        let mut map = self.tasks.lock().unwrap_or_else(|p| p.into_inner());
        let Some(rec) = map.get_mut(task_id) else {
            return;
        };
        rec.snapshot.output_tail.push_str(redacted_chunk);
        trim_tail_utf8(&mut rec.snapshot.output_tail, MAX_TASK_OUTPUT_BYTES);
    }

    pub fn finish_task(
        &self,
        task_id: &str,
        status: TaskStatus,
        exit_code: Option<i32>,
    ) -> Option<TaskSnapshot> {
        let finished = {
            let mut map = self.tasks.lock().unwrap_or_else(|p| p.into_inner());
            let rec = map.get_mut(task_id)?;
            rec.snapshot.status = status;
            rec.snapshot.exit_code = exit_code;
            rec.snapshot.finished_at = Some(Utc::now().to_rfc3339());
            rec.snapshot.clone()
        };
        if finished.owner == TaskOwner::Agent {
            if let Some(conv_id) = finished.conversation_id.as_ref() {
                let mut q = self
                    .pending_notifications
                    .lock()
                    .unwrap_or_else(|p| p.into_inner());
                q.entry(conv_id.clone()).or_default().push(finished.clone());
            }
        }
        Some(finished)
    }

    /// Remove a finished task from active UI memory (never kills a running task).
    pub fn dismiss_finished(&self, task_id: &str) -> bool {
        let mut map = self.tasks.lock().unwrap_or_else(|p| p.into_inner());
        let is_done = map
            .get(task_id)
            .map(|r| r.snapshot.status != TaskStatus::Running)
            .unwrap_or(false);
        if is_done {
            map.remove(task_id).is_some()
        } else {
            false
        }
    }

    pub fn drain_completed_notifications(&self, conv_id: &str) -> Vec<TaskSnapshot> {
        let mut q = self
            .pending_notifications
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        q.remove(conv_id).unwrap_or_default()
    }

    pub fn list_tasks(
        &self,
        workspace_id: Option<&str>,
        conversation_id: Option<&str>,
        running_only: bool,
    ) -> Vec<TaskSnapshot> {
        let map = self.tasks.lock().unwrap_or_else(|p| p.into_inner());
        let mut out: Vec<TaskSnapshot> = map
            .values()
            .filter(|r| {
                let ws_ok = workspace_id.is_none_or(|w| r.snapshot.workspace_id == w);
                let conv_ok = conversation_id.is_none_or(|c| r.snapshot.conversation_id.as_deref() == Some(c));
                let status_ok = !running_only || r.snapshot.status == TaskStatus::Running;
                ws_ok && conv_ok && status_ok
            })
            .map(|r| r.snapshot.clone())
            .collect();
        out.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        out
    }

    pub fn get_task_for_conv(&self, conv_id: &str, task_id: &str) -> CoreResult<TaskSnapshot> {
        let map = self.tasks.lock().unwrap_or_else(|p| p.into_inner());
        let Some(rec) = map.get(task_id) else {
            return Err(CoreError::NotFound(format!("task '{task_id}'")));
        };
        if rec.snapshot.owner != TaskOwner::Agent
            || rec.snapshot.conversation_id.as_deref() != Some(conv_id)
        {
            return Err(CoreError::NotFound(format!("task '{task_id}'")));
        }
        Ok(rec.snapshot.clone())
    }

    pub fn kill_task_for_conv(&self, conv_id: &str, task_id: &str) -> CoreResult<bool> {
        let tok = {
            let map = self.tasks.lock().unwrap_or_else(|p| p.into_inner());
            let Some(rec) = map.get(task_id) else {
                return Err(CoreError::NotFound(format!("task '{task_id}'")));
            };
            if rec.snapshot.owner != TaskOwner::Agent
                || rec.snapshot.conversation_id.as_deref() != Some(conv_id)
            {
                return Err(CoreError::NotFound(format!("task '{task_id}'")));
            }
            rec.cancel.clone()
        };
        tok.cancel();
        Ok(true)
    }

    /// Direct UI kill button — can cancel either a User or Agent task by its `task_id`.
    pub fn kill_any_ui(&self, task_id: &str) -> CoreResult<bool> {
        let tok = {
            let map = self.tasks.lock().unwrap_or_else(|p| p.into_inner());
            let Some(rec) = map.get(task_id) else {
                return Err(CoreError::NotFound(format!("task '{task_id}'")));
            };
            rec.cancel.clone()
        };
        tok.cancel();
        Ok(true)
    }

    pub fn kill_all(&self) {
        let tokens: Vec<CancellationToken> = {
            let map = self.tasks.lock().unwrap_or_else(|p| p.into_inner());
            map.values().map(|r| r.cancel.clone()).collect()
        };
        for tok in tokens {
            tok.cancel();
        }
    }
}

fn trim_tail_utf8(s: &mut String, max_bytes: usize) {
    if s.len() <= max_bytes {
        return;
    }
    let mut cut = s.len() - max_bytes;
    while !s.is_char_boundary(cut) {
        cut += 1;
    }
    s.drain(..cut);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_conv_isolation_and_next_turn_notifications() {
        let reg = TaskRegistry::default();
        let c1 = CancellationToken::new();
        reg.register_task("t-a".into(), TaskOwner::Agent, "ws1", Some("conv-a"), "cargo test".into(), false, c1.clone()).unwrap();
        reg.register_task("t-u".into(), TaskOwner::User, "ws1", Some("conv-a"), "npm run dev".into(), true, CancellationToken::new()).unwrap();

        // Cross-conversation and user-task access rejected as NotFound
        assert!(reg.get_task_for_conv("conv-b", "t-a").is_err());
        assert!(reg.kill_task_for_conv("conv-b", "t-a").is_err());
        assert!(reg.get_task_for_conv("conv-a", "t-u").is_err());

        // Same-conv agent access succeeds and completion queues notification
        reg.append_output("t-a", "ok\n");
        let snap = reg.get_task_for_conv("conv-a", "t-a").unwrap();
        assert_eq!(snap.output_tail, "ok\n");
        reg.finish_task("t-a", TaskStatus::Exited, Some(0)).unwrap();
        assert_eq!(reg.drain_completed_notifications("conv-a").len(), 1);
        assert!(reg.drain_completed_notifications("conv-a").is_empty());

        // Direct UI kill works on user task
        assert!(reg.kill_any_ui("t-u").unwrap());
    }

    #[test]
    fn caps_output_tail_and_agent_concurrency() {
        let reg = TaskRegistry::default();
        for i in 0..MAX_AGENT_TASKS_PER_CONV {
            reg.register_task(format!("t-{i}"), TaskOwner::Agent, "ws", Some("c1"), "sleep".into(), false, CancellationToken::new()).unwrap();
        }
        assert!(reg.register_task("overflow".into(), TaskOwner::Agent, "ws", Some("c1"), "sleep".into(), false, CancellationToken::new()).is_err());

        reg.append_output("t-0", &"x".repeat(MAX_TASK_OUTPUT_BYTES + 128));
        assert_eq!(reg.get_task_for_conv("c1", "t-0").unwrap().output_tail.len(), MAX_TASK_OUTPUT_BYTES);
    }
}
