use chrono::{DateTime, Utc};

use crate::error::{CoreError, CoreResult};
pub use crate::memory::lifecycle_types::{
    DreamPassReport, ForgetOutcome, SilentRecoveryHit, StoryEncodeInput, WakeDecision, WakeOutcome,
};
use crate::memory::store::MemoryStore;
use crate::memory::types::{EdgeRelation, MemoryEdge, MemoryNode, MemoryTier, RetrievalState};

/// Encode a waking episodic trace (`DRAFT` or `decision`) with strict source monitoring.
pub fn story_encode(store: &MemoryStore<'_>, input: StoryEncodeInput) -> CoreResult<MemoryNode> {
    if input.title.trim().is_empty() || input.content.trim().is_empty() {
        return Err(CoreError::Validation("memory title and content must be non-empty".into()));
    }
    let salience = input.salience.clamp(1, 3);
    let now = input.now_rfc3339.unwrap_or_else(|| Utc::now().to_rfc3339());
    let state = if salience == 3 {
        RetrievalState::Hot
    } else {
        RetrievalState::Warm
    };
    let node = MemoryNode {
        id: input.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
        workspace_id: input.workspace_id,
        conversation_id: input.conversation_id,
        tier: MemoryTier::Draft,
        register: input.register,
        retrieval_state: state,
        source_origin: input.source_origin,
        title: input.title,
        content: input.content,
        salience,
        valence: input.valence,
        script_match: input.script_match,
        weight: if salience == 3 { 1.0 } else { 0.0 },
        pinned: false,
        woven_state: None,
        awaiting_condition: None,
        shaped_mechanism: None,
        shaped_breaks_if: None,
        shaped_tax: None,
        relational_signature: None,
        contrast_attempted: None,
        contrast_failed_why: None,
        contrast_resolved_with: None,
        mapping_note: None,
        anchor_path: input.anchor_path,
        git_hash: None,
        first_observed_at: now.clone(),
        last_validated_at: now,
    };
    store.upsert_node(&node)?;
    Ok(node)
}

/// Offline NREM -> REM triage: cools/heats unpinned traces and flags `weight >= 3` promotion candidates.
pub fn dream_nrem_rem(store: &MemoryStore<'_>, now_rfc3339: &str) -> CoreResult<DreamPassReport> {
    let now = parse_ts(now_rfc3339)?;
    let mut report = DreamPassReport::default();

    for mut node in store.list_nodes()? {
        if node.pinned || matches!(node.retrieval_state, RetrievalState::Silent | RetrievalState::Parked) {
            continue;
        }
        let days = days_since(&node.last_validated_at, now);
        let validates = store.count_incoming_edges(&node.id, EdgeRelation::Validates.as_str())? as f64;
        let effective_weight = node.weight.max(validates);

        if node.tier != MemoryTier::Ltm && effective_weight >= 3.0 {
            if has_shaped_perspective(&node) {
                report.promotable_ids.push(node.id.clone());
            } else {
                report.missing_shaped_ids.push(node.id.clone());
            }
        }

        let next = classify_retrieval_state(effective_weight, node.salience, days);
        if next != node.retrieval_state {
            match next {
                RetrievalState::Hot => report.heated += 1,
                RetrievalState::Warm => report.warmed += 1,
                RetrievalState::Cold => report.cooled += 1,
                _ => {}
            }
            node.retrieval_state = next;
            store.upsert_node(&node)?;
        }
    }

    report.contradiction_edges = store.count_active_edges(EdgeRelation::Contradicts.as_str())?;
    Ok(report)
}

/// Promote a node to `ltm` while strictly enforcing the mandatory 3-part shaped perspective.
pub fn promote_to_ltm(
    store: &MemoryStore<'_>,
    node_id: &str,
    mechanism: &str,
    breaks_if: &str,
    tax: &str,
    now_rfc3339: &str,
) -> CoreResult<MemoryNode> {
    if mechanism.trim().is_empty() || breaks_if.trim().is_empty() || tax.trim().is_empty() {
        return Err(CoreError::Validation(
            "LTM promotion requires all three shaped perspective fields (mechanism, breaks_if, tax)".into(),
        ));
    }
    let mut node = require_node(store, node_id)?;
    node.tier = MemoryTier::Ltm;
    node.retrieval_state = if node.pinned {
        RetrievalState::Permastore
    } else {
        RetrievalState::Hot
    };
    node.shaped_mechanism = Some(mechanism.trim().to_string());
    node.shaped_breaks_if = Some(breaks_if.trim().to_string());
    node.shaped_tax = Some(tax.trim().to_string());
    node.last_validated_at = now_rfc3339.to_string();
    store.upsert_node(&node)?;
    Ok(node)
}

/// Precision-weighted `/wake` triage with `pinned` hard-blocks and `IFG hold` parking.
pub fn wake_triage(
    store: &MemoryStore<'_>,
    residue_id: &str,
    decision: WakeDecision,
    now_rfc3339: &str,
) -> CoreResult<WakeOutcome> {
    let mut residue = require_node(store, residue_id)?;
    match decision {
        WakeDecision::Assimilate { target_id } => {
            let _ = require_node(store, &target_id)?;
            residue.woven_state = Some("true".into());
            residue.awaiting_condition = None;
            store.upsert_node(&residue)?;
            link(store, &residue.id, &target_id, EdgeRelation::RelatesTo, None, now_rfc3339)?;
            Ok(WakeOutcome::Woven { state: "assimilated".into() })
        }
        WakeDecision::Accommodate { target_id, note } => {
            let target = require_node(store, &target_id)?;
            if target.pinned {
                return Ok(WakeOutcome::BlockedByPinned { target_id });
            }
            residue.woven_state = Some("true".into());
            residue.awaiting_condition = None;
            store.upsert_node(&residue)?;
            link(store, &residue.id, &target_id, EdgeRelation::Reconsolidates, Some(note), now_rfc3339)?;
            Ok(WakeOutcome::Woven { state: "accommodated".into() })
        }
        WakeDecision::Parallel { note } => {
            residue.woven_state = Some("true".into());
            residue.awaiting_condition = None;
            residue.script_match = Some(note);
            store.upsert_node(&residue)?;
            Ok(WakeOutcome::Woven { state: "parallel".into() })
        }
        WakeDecision::Park { awaiting_condition } => {
            residue.retrieval_state = RetrievalState::Parked;
            residue.woven_state = Some("parked".into());
            residue.awaiting_condition = Some(awaiting_condition.clone());
            store.upsert_node(&residue)?;
            Ok(WakeOutcome::Parked { awaiting_condition })
        }
        WakeDecision::Discard => {
            residue.woven_state = Some("na".into());
            residue.awaiting_condition = None;
            store.upsert_node(&residue)?;
            Ok(WakeOutcome::Discarded)
        }
    }
}

/// Active forgetting: silences eligible temporal traces while protecting immune registers.
pub fn forget_silence(
    store: &MemoryStore<'_>,
    node_id: &str,
    git_hash: &str,
    now_rfc3339: &str,
) -> CoreResult<ForgetOutcome> {
    if git_hash.trim().is_empty() {
        return Err(CoreError::Validation("forget_silence requires a non-empty git_hash".into()));
    }
    let mut node = require_node(store, node_id)?;
    if node.tier == MemoryTier::Dissolved && node.retrieval_state == RetrievalState::Silent {
        return Ok(ForgetOutcome::AlreadySilent);
    }
    if node.pinned || node.retrieval_state == RetrievalState::Permastore {
        return Ok(ForgetOutcome::Immune { reason: "pinned permastore".into() });
    }
    if node.retrieval_state == RetrievalState::Parked || node.woven_state.as_deref() == Some("parked") {
        return Ok(ForgetOutcome::Immune { reason: "parked IFG hold".into() });
    }
    if node.tier == MemoryTier::Ltm {
        return Ok(ForgetOutcome::Immune { reason: "long-term memory is never deleted".into() });
    }
    let now = parse_ts(now_rfc3339)?;
    if days_since(&node.last_validated_at, now) < 7.0 {
        return Ok(ForgetOutcome::Immune { reason: "inside 7-day active consolidation window".into() });
    }
    node.tier = MemoryTier::Dissolved;
    node.retrieval_state = RetrievalState::Silent;
    node.git_hash = Some(git_hash.trim().to_string());
    store.upsert_node(&node)?;
    Ok(ForgetOutcome::Silenced { git_hash: git_hash.trim().to_string() })
}

/// Explicit-only asymmetric cue recovery over silent engrams (transient; never mutates state).
pub fn cue_recover(store: &MemoryStore<'_>, query: &str, limit: usize) -> CoreResult<Vec<SilentRecoveryHit>> {
    let rows = store.search_silent_fts(query, limit)?;
    Ok(rows
        .into_iter()
        .map(|(hit, git_hash)| SilentRecoveryHit {
            hit,
            git_hash,
            transient: true,
        })
        .collect())
}

fn require_node(store: &MemoryStore<'_>, id: &str) -> CoreResult<MemoryNode> {
    store
        .get_node(id)?
        .ok_or_else(|| CoreError::NotFound(format!("memory node '{id}' not found")))
}

fn link(
    store: &MemoryStore<'_>,
    from_id: &str,
    to_id: &str,
    relation: EdgeRelation,
    note: Option<String>,
    now: &str,
) -> CoreResult<()> {
    store.upsert_edge(&MemoryEdge {
        id: uuid::Uuid::new_v4().to_string(),
        from_id: from_id.to_string(),
        to_id: to_id.to_string(),
        relation,
        valid_from: now.to_string(),
        valid_until: None,
        note,
        created_at: now.to_string(),
    })
}

fn has_shaped_perspective(node: &MemoryNode) -> bool {
    let ok = |opt: &Option<String>| opt.as_deref().is_some_and(|s| !s.trim().is_empty());
    ok(&node.shaped_mechanism) && ok(&node.shaped_breaks_if) && ok(&node.shaped_tax)
}

fn classify_retrieval_state(weight: f64, salience: i64, days: f64) -> RetrievalState {
    if (weight >= 3.0 && days <= 30.0) || (salience == 3 && days <= 7.0) {
        RetrievalState::Hot
    } else if weight >= 1.0 || days <= 90.0 {
        RetrievalState::Warm
    } else {
        RetrievalState::Cold
    }
}

fn parse_ts(raw: &str) -> CoreResult<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .map_err(|e| CoreError::Validation(format!("invalid RFC3339 timestamp '{raw}': {e}")))
}

fn days_since(iso: &str, now: DateTime<Utc>) -> f64 {
    parse_ts(iso)
        .map(|then| ((now - then).num_seconds().max(0) as f64) / 86_400.0)
        .unwrap_or(0.0)
}
