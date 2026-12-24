pub mod indexer;
pub mod lifecycle;
pub mod lifecycle_types;
pub mod short_term;
pub mod store;
mod store_row;
pub mod types;
pub mod wake_pass;

pub use indexer::index_layout;
pub use lifecycle::{
    cue_recover, dream_nrem_rem, forget_silence, promote_to_ltm, story_encode, wake_triage,
};
pub use lifecycle_types::{
    DreamPassReport, ForgetOutcome, SilentRecoveryHit, StoryEncodeInput, WakeDecision, WakeOutcome,
};
pub use short_term::{
    focus_evict, focus_list, focus_upsert, FocusChunk, FocusSlotStatus, FocusUpsertResult,
    DEFAULT_FOCUS_CAPACITY,
};
pub use store::MemoryStore;
pub use types::{
    BrainLayout, EdgeRelation, IndexStats, MemoryEdge, MemoryHit, MemoryNode, MemoryRegister,
    MemoryTier, MemoryValence, RetrievalState, SourceOrigin,
};
pub use wake_pass::{
    run_wake_pass, run_wake_pass_for_unwoven, WakeCandidate, WakeConfidence, WakePassReport,
};

#[cfg(test)]
mod lifecycle_tests;
#[cfg(test)]
mod wake_short_term_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::db::BrainDb;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn migration_008_store_and_silent_exclusion() {
        let db = BrainDb::open_in_memory().unwrap();
        db.with_conn(|conn| {
            let store = MemoryStore::new(conn);
            let hot = MemoryNode {
                id: "node-hot".into(),
                workspace_id: None,
                conversation_id: None,
                tier: MemoryTier::Ltm,
                register: MemoryRegister::Pattern,
                retrieval_state: RetrievalState::Hot,
                source_origin: SourceOrigin::AgentSelf,
                title: "Concurrent Drain".into(),
                content: "Drain bounded mpsc channels with tokio::join!.".into(),
                salience: 3,
                valence: MemoryValence::Mixed,
                script_match: Some("novel".into()),
                weight: 3.0,
                pinned: false,
                woven_state: None,
                awaiting_condition: None,
                shaped_mechanism: Some("Prevents backpressure deadlock.".into()),
                shaped_breaks_if: Some("Unbounded channel.".into()),
                shaped_tax: Some("Two concurrent futures.".into()),
                anchor_path: Some("long-term/patterns.md".into()),
                git_hash: None,
                first_observed_at: "2026-12-21T00:00:00Z".into(),
                last_validated_at: "2026-12-21T00:00:00Z".into(),
            };
            let mut silent = hot.clone();
            silent.id = "node-silent".into();
            silent.title = "Old Channel Note".into();
            silent.tier = MemoryTier::Dissolved;
            silent.retrieval_state = RetrievalState::Silent;

            store.upsert_node(&hot)?;
            store.upsert_node(&silent)?;
            store.upsert_edge(&MemoryEdge {
                id: "edge-1".into(),
                from_id: hot.id.clone(),
                to_id: silent.id.clone(),
                relation: EdgeRelation::Supersedes,
                valid_from: "2026-12-21T00:00:00Z".into(),
                valid_until: None,
                note: None,
                created_at: "2026-12-21T00:00:00Z".into(),
            })?;

            assert_eq!(store.count_nodes()?, 2);
            assert_eq!(store.count_edges()?, 1);

            let hits = store.search_fts("channel", 10)?;
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].id, "node-hot");
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn indexer_reads_both_layouts_idempotently() {
        let dir = tempdir().unwrap();
        let agents = dir.path().join("agents_brain");
        fs::create_dir_all(agents.join("long-term")).unwrap();
        fs::write(
            agents.join("long-term/patterns.md"),
            "# Patterns\n\n## Reuse Seams\n**weight**: 11 | **pinned**: true\n\nReuse existing owners.\n",
        )
        .unwrap();
        fs::write(
            agents.join("dissolved.md"),
            "# Dissolved\n\n## [2026-12-21] — Dissolution Pass\n\n- **Old baseline** | git: aec5797\n",
        )
        .unwrap();

        let crust = dir.path().join("crust_brain");
        fs::create_dir_all(crust.join("conversations/c1")).unwrap();
        fs::write(
            crust.join("conversations/c1/story.md"),
            "# Story\n\n## Goal\nBuild memory index cleanly.\n",
        )
        .unwrap();

        let db = BrainDb::open_in_memory().unwrap();
        db.with_conn(|conn| {
            let store = MemoryStore::new(conn);
            let s1 = index_layout(&store, &BrainLayout::AgentsDir { brain_root: agents.clone() })?;
            let s2 = index_layout(&store, &BrainLayout::CrustAgent { brain_root: crust.clone() })?;
            let s3 = index_layout(&store, &BrainLayout::AgentsDir { brain_root: agents })?;

            assert_eq!(s1.files_read, 2);
            assert_eq!(s1.silent_nodes_indexed, 1);
            assert_eq!(s2.nodes_indexed, 1);
            assert_eq!(s3.nodes_indexed, 2);
            assert_eq!(store.count_nodes()?, 3);

            let hits = store.search_fts("Reuse", 5)?;
            assert_eq!(hits.len(), 1);
            assert!(hits[0].pinned);
            assert_eq!(hits[0].retrieval_state, "permastore");
            assert!((hits[0].weight - 11.0).abs() < f64::EPSILON);
            Ok(())
        })
        .unwrap();
    }
}
