pub mod classifier;
pub mod compass;
pub mod gephyros;
pub mod gephyros_conscience;
pub mod gephyros_loop;
pub mod gephyros_types;
pub mod policy;
pub mod prefix;
pub mod safety_floor;

#[cfg(test)]
mod compass_tests;
#[cfg(test)]
mod gephyros_conscience_tests;
#[cfg(test)]
mod gephyros_loop_tests;
#[cfg(test)]
mod gephyros_tests;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::brain::db::BrainDb;
use crate::brain::types::ClassifierConditionRecord;
use crate::error::{CoreError, CoreResult};
use crate::gate::classifier::{condition_matches, validate_classifier_condition};
use crate::gate::policy::GatePromptSpec;
use crate::gate::prefix::{matches_prefix_rules, validate_prefix_rule};
use crate::security::web_policy::{
    normalize_web_pattern, parse_and_validate_https_url, pattern_matches_target, WebRuleAction,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GateDecision {
    AllowOnce,
    AlwaysAllowPrefix { prefix: String },
    AlwaysAllowSite { pattern: String },
    AlwaysDenySite { pattern: String },
    SaveCondition {
        tool_matcher: String,
        condition_kind: String,
        pattern: String,
        action: String,
        description: String,
        session_only: bool,
    },
    DenyWithGuidance { guidance: String },
    Deny { reason: Option<String> },
}

#[derive(Debug, Clone, Serialize)]
pub struct PendingGateSnapshot {
    pub gate_id: String,
    pub conversation_id: String,
    pub turn_id: String,
    pub tool_run_id: String,
    pub spec: GatePromptSpec,
}

struct PendingGateEntry {
    snapshot: PendingGateSnapshot,
    workspace_id: String,
    raw_command: Option<String>,
    tx: oneshot::Sender<GateDecision>,
}

/// Async human-in-the-loop Permission Gate coordinator.
/// Uses `std::sync::Mutex` (never held across `.await`), insert-before-emit ordering,
/// RAII cleanup on cancellation/panic, and server-side rule re-validation on resolve.
#[derive(Clone)]
pub struct GateCoordinator {
    pending: Arc<Mutex<HashMap<String, PendingGateEntry>>>,
    /// In-memory session-scoped whitelists keyed by `conversation_id` (never persisted to SQLite).
    session_whitelists: Arc<Mutex<HashMap<String, Vec<ClassifierConditionRecord>>>>,
    questions: crate::tools::ask_question::QuestionCoordinator,
    db: BrainDb,
}

impl GateCoordinator {
    pub fn new(db: BrainDb) -> Self {
        Self {
            pending: Arc::new(Mutex::new(HashMap::new())),
            session_whitelists: Arc::new(Mutex::new(HashMap::new())),
            questions: crate::tools::ask_question::QuestionCoordinator::default(),
            db,
        }
    }

    pub fn questions(&self) -> &crate::tools::ask_question::QuestionCoordinator {
        &self.questions
    }

    pub fn add_session_whitelist(
        &self,
        conversation_id: &str,
        cond: ClassifierConditionRecord,
    ) -> CoreResult<()> {
        validate_classifier_condition(
            &cond.tool_matcher,
            &cond.condition_kind,
            &cond.pattern,
            &cond.action,
        )?;
        let mut map = self
            .session_whitelists
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        map.entry(conversation_id.to_string()).or_default().push(cond);
        Ok(())
    }

    pub fn list_session_whitelist(&self, conversation_id: &str) -> Vec<ClassifierConditionRecord> {
        let map = self
            .session_whitelists
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        map.get(conversation_id).cloned().unwrap_or_default()
    }

    pub fn clear_session_whitelist(&self, conversation_id: &str) {
        let mut map = self
            .session_whitelists
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        map.remove(conversation_id);
    }

    pub fn clear_all_session_whitelists(&self) {
        let mut map = self
            .session_whitelists
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        map.clear();
    }

    /// Unblock all pending permission gates and wipe ephemeral session whitelists on shutdown.
    pub fn cancel_all(&self) {
        let entries: Vec<PendingGateEntry> = {
            let mut map = self
                .pending
                .lock()
                .unwrap_or_else(|p| p.into_inner());
            map.drain().map(|(_, v)| v).collect()
        };
        for entry in entries {
            let _ = entry.tx.send(GateDecision::Deny {
                reason: Some("Application shutting down".into()),
            });
        }
        self.questions.cancel_all();
        self.clear_all_session_whitelists();
    }

    pub fn matches_session_whitelist(
        &self,
        conversation_id: &str,
        tool_name: &str,
        target: &str,
    ) -> bool {
        let map = self
            .session_whitelists
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        map.get(conversation_id)
            .map(|list| {
                list.iter()
                    .any(|c| c.action == "allow" && condition_matches(c, tool_name, target))
            })
            .unwrap_or(false)
    }

    pub fn list_pending_for_conversation(&self, conv_id: &str) -> Vec<PendingGateSnapshot> {
        let map = self
            .pending
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.values()
            .filter(|e| e.snapshot.conversation_id == conv_id)
            .map(|e| e.snapshot.clone())
            .collect()
    }

    /// Register a pending gate BEFORE emitting the UI event, then pause until
    /// `resolve()` is called or `cancel` fires.
    #[allow(clippy::too_many_arguments)]
    pub async fn request_approval<F>(
        &self,
        workspace_id: String,
        conversation_id: String,
        turn_id: String,
        tool_run_id: String,
        raw_command: Option<String>,
        spec: GatePromptSpec,
        cancel: CancellationToken,
        emit_request: F,
    ) -> CoreResult<(String, GateDecision)>
    where
        F: FnOnce(&PendingGateSnapshot),
    {
        let gate_id = Uuid::new_v4().to_string();
        let snapshot = PendingGateSnapshot {
            gate_id: gate_id.clone(),
            conversation_id,
            turn_id,
            tool_run_id,
            spec,
        };
        let (tx, rx) = oneshot::channel();

        {
            let mut map = self
                .pending
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            map.insert(
                gate_id.clone(),
                PendingGateEntry {
                    snapshot: snapshot.clone(),
                    workspace_id,
                    raw_command,
                    tx,
                },
            );
        }

        let _guard = PendingGateGuard {
            pending: self.pending.clone(),
            gate_id: gate_id.clone(),
        };

        emit_request(&snapshot);

        tokio::select! {
            biased;
            _ = cancel.cancelled() => Err(CoreError::Cancelled),
            res = rx => match res {
                Ok(decision) => Ok((gate_id, decision)),
                Err(_) => Err(CoreError::Cancelled),
            }
        }
    }

    /// Resolve a pending gate atomically. Server-side re-validates `AlwaysAllowPrefix`
    /// and `AlwaysAllowSite`/`AlwaysDenySite` rules before persisting to SQLite and waking the loop.
    pub fn resolve(&self, gate_id: &str, decision: GateDecision) -> CoreResult<Option<String>> {
        let entry = {
            let mut map = self
                .pending
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            map.remove(gate_id)
                .ok_or_else(|| CoreError::GateNotFound(gate_id.to_string()))?
        };

        let mut saved_rule = None;
        match &decision {
            GateDecision::AlwaysAllowPrefix { prefix } => {
                if !entry.snapshot.spec.allow_prefix_option {
                    return Err(CoreError::Validation(
                        "prefix auto-allow is not permitted for this gated action".into(),
                    ));
                }
                validate_prefix_rule(prefix).map_err(CoreError::Validation)?;
                let raw_cmd = entry.raw_command.as_deref().unwrap_or("");
                if !matches_prefix_rules(raw_cmd, std::slice::from_ref(prefix)) {
                    return Err(CoreError::Validation(
                        "supplied prefix does not match the gated command".into(),
                    ));
                }
                self.db
                    .add_permission_rule(&entry.workspace_id, "command_prefix", prefix)?;
                saved_rule = Some(prefix.clone());
            }
            GateDecision::AlwaysAllowSite { pattern } | GateDecision::AlwaysDenySite { pattern } => {
                if !entry.snapshot.spec.allow_site_options {
                    return Err(CoreError::Validation(
                        "site allow/deny persistence is not permitted for this gated action".into(),
                    ));
                }
                let normalized = normalize_web_pattern(pattern)?;
                let raw_url = entry.raw_command.as_deref().unwrap_or("");
                let target = parse_and_validate_https_url(raw_url)?;
                if !pattern_matches_target(&normalized, &target) {
                    return Err(CoreError::Validation(
                        "supplied site pattern does not match the gated URL".into(),
                    ));
                }
                let action = if matches!(decision, GateDecision::AlwaysAllowSite { .. }) {
                    WebRuleAction::Allow
                } else {
                    WebRuleAction::Deny
                };
                self.db
                    .upsert_web_permission_rule(None, action, &normalized)?;
                saved_rule = Some(normalized);
            }
            GateDecision::SaveCondition {
                tool_matcher,
                condition_kind,
                pattern,
                action,
                description,
                session_only,
            } => {
                validate_classifier_condition(tool_matcher, condition_kind, pattern, action)?;
                if *session_only {
                    self.add_session_whitelist(
                        &entry.snapshot.conversation_id,
                        ClassifierConditionRecord {
                            id: Uuid::new_v4().to_string(),
                            workspace_id: Some(entry.workspace_id.clone()),
                            tool_matcher: tool_matcher.clone(),
                            condition_kind: condition_kind.clone(),
                            pattern: pattern.clone(),
                            action: action.clone(),
                            description: description.clone(),
                            created_at: chrono::Utc::now().to_rfc3339(),
                        },
                    )?;
                } else {
                    self.db.add_classifier_condition(
                        Some(&entry.workspace_id),
                        tool_matcher,
                        condition_kind,
                        pattern,
                        action,
                        description,
                    )?;
                }
                saved_rule = Some(pattern.clone());
            }
            GateDecision::AllowOnce
            | GateDecision::DenyWithGuidance { .. }
            | GateDecision::Deny { .. } => {}
        }

        let _ = entry.tx.send(decision);
        Ok(saved_rule)
    }
}

struct PendingGateGuard {
    pending: Arc<Mutex<HashMap<String, PendingGateEntry>>>,
    gate_id: String,
}

impl Drop for PendingGateGuard {
    fn drop(&mut self) {
        if let Ok(mut map) = self.pending.lock() {
            map.remove(&self.gate_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::policy::GateReason;

    #[tokio::test]
    async fn coordinator_validates_prefix_persists_rule_and_cleans_up_on_cancel() {
        let db = BrainDb::open_in_memory().unwrap();
        let ws = db.add_or_get_workspace("W", "/tmp/w", None, false).unwrap();
        let coord = GateCoordinator::new(db.clone());
        let coord_bg = coord.clone();
        let cancel = CancellationToken::new();

        let spec = GatePromptSpec {
            tool_name: "run_command".into(),
            tool_summary: "Run cargo test".into(),
            reason: GateReason::SecureCommand,
            reason_detail: "Secure".into(),
            target_display: "cargo test --lib".into(),
            allow_prefix_option: true,
            suggested_prefix: Some("cargo test".into()),
            allow_site_options: false,
            suggested_site: None,
        };

        let (_, decision) = coord
            .request_approval(
                ws.id.clone(),
                "conv1".into(),
                "turn1".into(),
                "tr1".into(),
                Some("cargo test --lib".into()),
                spec,
                cancel,
                move |snap| {
                    let gid = snap.gate_id.clone();
                    let c = coord_bg.clone();
                    tokio::spawn(async move {
                        c.resolve(
                            &gid,
                            GateDecision::AlwaysAllowPrefix {
                                prefix: "cargo test".into(),
                            },
                        )
                        .unwrap();
                    });
                },
            )
            .await
            .unwrap();

        assert!(matches!(decision, GateDecision::AlwaysAllowPrefix { .. }));
        assert_eq!(db.list_permission_rules(&ws.id).unwrap().len(), 1);
        assert!(coord.list_pending_for_conversation("conv1").is_empty());
    }

    #[tokio::test]
    async fn session_whitelist_stays_in_memory_and_never_touches_sqlite() {
        let db = BrainDb::open_in_memory().unwrap();
        let ws = db.add_or_get_workspace("W", "/tmp/w", None, false).unwrap();
        let coord = GateCoordinator::new(db.clone());
        let coord_bg = coord.clone();
        let spec = GatePromptSpec {
            tool_name: "write_to_file".into(),
            tool_summary: "Write temp".into(),
            reason: GateReason::OutsideBoundary,
            reason_detail: "Outside".into(),
            target_display: "/tmp/cache/a.txt".into(),
            allow_prefix_option: false,
            suggested_prefix: None,
            allow_site_options: false,
            suggested_site: None,
        };
        let (_, decision) = coord
            .request_approval(
                ws.id.clone(),
                "conv_sess".into(),
                "t1".into(),
                "tr1".into(),
                None,
                spec,
                CancellationToken::new(),
                move |snap| {
                    let gid = snap.gate_id.clone();
                    let c = coord_bg.clone();
                    tokio::spawn(async move {
                        c.resolve(
                            &gid,
                            GateDecision::SaveCondition {
                                tool_matcher: "write_to_file".into(),
                                condition_kind: "path_prefix".into(),
                                pattern: "/tmp/cache".into(),
                                action: "allow".into(),
                                description: "Session temp".into(),
                                session_only: true,
                            },
                        )
                        .unwrap();
                    });
                },
            )
            .await
            .unwrap();
        assert!(matches!(decision, GateDecision::SaveCondition { session_only: true, .. }));
        assert!(db.list_classifier_conditions(Some(&ws.id)).unwrap().is_empty());
        assert!(coord.matches_session_whitelist("conv_sess", "write_to_file", "/tmp/cache/b.txt"));
        assert!(!coord.matches_session_whitelist("other_conv", "write_to_file", "/tmp/cache/b.txt"));
        coord.clear_session_whitelist("conv_sess");
        assert!(!coord.matches_session_whitelist("conv_sess", "write_to_file", "/tmp/cache/b.txt"));
    }
}
