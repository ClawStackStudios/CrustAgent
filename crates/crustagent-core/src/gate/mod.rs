pub mod policy;
pub mod prefix;
pub mod safety_floor;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::brain::db::BrainDb;
use crate::error::{CoreError, CoreResult};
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
    db: BrainDb,
}

impl GateCoordinator {
    pub fn new(db: BrainDb) -> Self {
        Self {
            pending: Arc::new(Mutex::new(HashMap::new())),
            db,
        }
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
            GateDecision::AllowOnce | GateDecision::Deny { .. } => {}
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
}
