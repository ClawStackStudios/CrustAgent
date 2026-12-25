use rusqlite::Row;

use crate::memory::types::{
    MemoryNode, MemoryRegister, MemoryTier, MemoryValence, RetrievalState, SourceOrigin,
};

pub(crate) const NODE_COLUMNS: &str = "\
    id, workspace_id, conversation_id, tier, register, retrieval_state, \
    source_origin, title, content, salience, valence, script_match, \
    weight, pinned, woven_state, awaiting_condition, \
    shaped_mechanism, shaped_breaks_if, shaped_tax, \
    anchor_path, git_hash, first_observed_at, last_validated_at, \
    relational_signature, contrast_attempted, contrast_failed_why, \
    contrast_resolved_with, mapping_note";

pub(crate) fn sanitize_fts_query(raw: &str) -> String {
    raw.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|tok| !tok.is_empty())
        .map(|tok| format!("\"{tok}\""))
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn state_gain_str(state: &str) -> f64 {
    match state {
        "permastore" => 2.5,
        "hot" => 2.0,
        "warm" => 1.0,
        "parked" => 0.5,
        "cold" => 0.35,
        _ => 0.0,
    }
}

pub(crate) fn row_to_node(r: &Row<'_>) -> rusqlite::Result<MemoryNode> {
    let tier = match r.get::<_, String>(3)?.as_str() {
        "active" => MemoryTier::Active,
        "draft" => MemoryTier::Draft,
        "consolidated" => MemoryTier::Consolidated,
        "ltm" => MemoryTier::Ltm,
        "dream_residue" => MemoryTier::DreamResidue,
        _ => MemoryTier::Dissolved,
    };
    let register = match r.get::<_, String>(4)?.as_str() {
        "story" => MemoryRegister::Story,
        "decision" => MemoryRegister::Decision,
        "pattern" => MemoryRegister::Pattern,
        "learning" => MemoryRegister::Learning,
        "constraint" => MemoryRegister::Constraint,
        "dream_learning" => MemoryRegister::DreamLearning,
        _ => MemoryRegister::ActiveContext,
    };
    let retrieval_state = match r.get::<_, String>(5)?.as_str() {
        "permastore" => RetrievalState::Permastore,
        "hot" => RetrievalState::Hot,
        "warm" => RetrievalState::Warm,
        "cold" => RetrievalState::Cold,
        "parked" => RetrievalState::Parked,
        _ => RetrievalState::Silent,
    };
    let source_origin = match r.get::<_, String>(6)?.as_str() {
        "user" => SourceOrigin::User,
        "collaborative" => SourceOrigin::Collaborative,
        _ => SourceOrigin::AgentSelf,
    };
    let valence = match r.get::<_, String>(10)?.as_str() {
        "positive" => MemoryValence::Positive,
        "negative" => MemoryValence::Negative,
        "mixed" => MemoryValence::Mixed,
        _ => MemoryValence::Neutral,
    };
    Ok(MemoryNode {
        id: r.get(0)?,
        workspace_id: r.get(1)?,
        conversation_id: r.get(2)?,
        tier,
        register,
        retrieval_state,
        source_origin,
        title: r.get(7)?,
        content: r.get(8)?,
        salience: r.get(9)?,
        valence,
        script_match: r.get(11)?,
        weight: r.get(12)?,
        pinned: r.get::<_, i64>(13)? != 0,
        woven_state: r.get(14)?,
        awaiting_condition: r.get(15)?,
        shaped_mechanism: r.get(16)?,
        shaped_breaks_if: r.get(17)?,
        shaped_tax: r.get(18)?,
        anchor_path: r.get(19)?,
        git_hash: r.get(20)?,
        first_observed_at: r.get(21)?,
        last_validated_at: r.get(22)?,
        relational_signature: r.get(23)?,
        contrast_attempted: r.get(24)?,
        contrast_failed_why: r.get(25)?,
        contrast_resolved_with: r.get(26)?,
        mapping_note: r.get(27)?,
    })
}
