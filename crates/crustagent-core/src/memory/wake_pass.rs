use serde::{Deserialize, Serialize};

use crate::error::CoreResult;
use crate::memory::lifecycle::wake_triage;
use crate::memory::lifecycle_types::{WakeDecision, WakeOutcome};
use crate::memory::store::MemoryStore;
use crate::memory::types::MemoryTier;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WakeConfidence {
    High,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WakeCandidate {
    pub residue_id: String,
    pub target_id: Option<String>,
    pub confidence: WakeConfidence,
    pub conflict: bool,
    pub label: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WakePassReport {
    pub woven: Vec<String>,
    pub parked: Vec<String>,
    pub blocked: Vec<String>,
    pub discarded: Vec<String>,
    pub skipped_already_woven: Vec<String>,
    pub priming_lines: Vec<String>,
}

/// Precision-weighted `/wake` triage pass over explicit dream-residue candidates.
/// Idempotent: skips nodes already marked `woven_state = "true"` or `"na"`.
/// Never overwrites `pinned` LTM nodes; records them in `report.blocked`.
pub fn run_wake_pass(
    store: &MemoryStore<'_>,
    candidates: &[WakeCandidate],
    now_rfc3339: &str,
) -> CoreResult<WakePassReport> {
    let mut report = WakePassReport::default();

    for cand in candidates {
        let Some(existing) = store.get_node(&cand.residue_id)? else {
            continue;
        };
        if matches!(existing.woven_state.as_deref(), Some("true") | Some("na")) {
            report.skipped_already_woven.push(cand.residue_id.clone());
            continue;
        }

        let decision = choose_decision(cand);
        let outcome = wake_triage(store, &cand.residue_id, decision, now_rfc3339)?;
        record_outcome(&mut report, cand, outcome);
    }

    Ok(report)
}

/// Convenience scanner running `run_wake_pass` over every unwoven `DreamResidue` node.
pub fn run_wake_pass_for_unwoven(
    store: &MemoryStore<'_>,
    now_rfc3339: &str,
) -> CoreResult<WakePassReport> {
    let candidates: Vec<WakeCandidate> = store
        .list_nodes()?
        .into_iter()
        .filter(|n| n.tier == MemoryTier::DreamResidue)
        .filter(|n| {
            matches!(n.woven_state.as_deref(), None | Some("unwoven"))
        })
        .map(|n| WakeCandidate {
            residue_id: n.id,
            target_id: None,
            confidence: if n.salience >= 2 {
                WakeConfidence::High
            } else {
                WakeConfidence::Low
            },
            conflict: false,
            label: n.title,
            note: Some("auto-triaged from unwoven dream residue".into()),
        })
        .collect();

    run_wake_pass(store, &candidates, now_rfc3339)
}

fn choose_decision(cand: &WakeCandidate) -> WakeDecision {
    if cand.conflict {
        if let Some(target_id) = cand.target_id.clone() {
            return WakeDecision::Accommodate {
                target_id,
                note: cand.note.clone().unwrap_or_else(|| cand.label.clone()),
            };
        }
    }
    if cand.confidence == WakeConfidence::Low {
        return WakeDecision::Park {
            awaiting_condition: cand
                .note
                .clone()
                .unwrap_or_else(|| "corroborating evidence".into()),
        };
    }
    if let Some(target_id) = cand.target_id.clone() {
        return WakeDecision::Assimilate { target_id };
    }
    WakeDecision::Parallel {
        note: cand.note.clone().unwrap_or_else(|| "parallel".into()),
    }
}

fn record_outcome(report: &mut WakePassReport, cand: &WakeCandidate, outcome: WakeOutcome) {
    match outcome {
        WakeOutcome::Woven { state } => {
            report.woven.push(cand.residue_id.clone());
            report.priming_lines.push(format!("[{state}] {}", cand.label));
        }
        WakeOutcome::Parked { .. } => {
            report.parked.push(cand.residue_id.clone());
        }
        WakeOutcome::BlockedByPinned { .. } => {
            report.blocked.push(cand.residue_id.clone());
        }
        WakeOutcome::Discarded => {
            report.discarded.push(cand.residue_id.clone());
        }
    }
}
