use crate::brain::db::BrainDb;
use crate::memory::lifecycle::story_encode;
use crate::memory::lifecycle_types::StoryEncodeInput;
use crate::memory::short_term::{
    focus_evict, focus_list, focus_upsert, FocusChunk, FocusSlotStatus, DEFAULT_FOCUS_CAPACITY,
};
use crate::memory::store::MemoryStore;
use crate::memory::types::{
    MemoryRegister, MemoryTier, MemoryValence, RetrievalState, SourceOrigin,
};
use crate::memory::wake_pass::{
    run_wake_pass, run_wake_pass_for_unwoven, WakeCandidate, WakeConfidence,
};

#[test]
fn wake_pass_weaves_parks_blocks_and_is_idempotent() {
    let db = BrainDb::open_in_memory().unwrap();
    db.with_conn(|conn| {
        let store = MemoryStore::new(conn);
        let mut pinned = story_encode(
            &store,
            StoryEncodeInput {
                id: Some("ltm-pin".into()),
                workspace_id: None,
                conversation_id: None,
                register: MemoryRegister::Constraint,
                source_origin: SourceOrigin::Collaborative,
                title: "Trust Boundary".into(),
                content: "Keep gates separate.".into(),
                salience: 3,
                valence: MemoryValence::Positive,
                script_match: None,
                anchor_path: None,
                now_rfc3339: Some("2026-12-20T00:00:00Z".into()),
            },
        )?;
        pinned.pinned = true;
        pinned.retrieval_state = RetrievalState::Permastore;
        store.upsert_node(&pinned)?;

        let make_res = |id: &str, title: &str, salience: i64| -> _ {
            let mut n = story_encode(
                &store,
                StoryEncodeInput {
                    id: Some(id.into()),
                    workspace_id: None,
                    conversation_id: None,
                    register: MemoryRegister::DreamLearning,
                    source_origin: SourceOrigin::AgentSelf,
                    title: title.into(),
                    content: format!("Residue for {title}"),
                    salience,
                    valence: MemoryValence::Neutral,
                    script_match: None,
                    anchor_path: None,
                    now_rfc3339: Some("2026-12-22T00:00:00Z".into()),
                },
            )
            .unwrap();
            n.tier = MemoryTier::DreamResidue;
            store.upsert_node(&n).unwrap();
        };
        make_res("r-safe", "Safe Seed", 2);
        make_res("r-low", "Uncertain Note", 1);
        make_res("r-pin", "Pinned Clash", 3);

        let cands = vec![
            WakeCandidate {
                residue_id: "r-safe".into(),
                target_id: None,
                confidence: WakeConfidence::High,
                conflict: false,
                label: "Safe Seed".into(),
                note: None,
            },
            WakeCandidate {
                residue_id: "r-low".into(),
                target_id: None,
                confidence: WakeConfidence::Low,
                conflict: false,
                label: "Uncertain Note".into(),
                note: Some("awaiting second hit".into()),
            },
            WakeCandidate {
                residue_id: "r-pin".into(),
                target_id: Some("ltm-pin".into()),
                confidence: WakeConfidence::High,
                conflict: true,
                label: "Pinned Clash".into(),
                note: Some("conflicts with pinned".into()),
            },
        ];

        let r1 = run_wake_pass(&store, &cands, "2026-12-23T00:00:00Z")?;
        assert_eq!(r1.woven, vec!["r-safe"]);
        assert_eq!(r1.parked, vec!["r-low"]);
        assert_eq!(r1.blocked, vec!["r-pin"]);
        assert_eq!(r1.priming_lines.len(), 1);

        // Re-running skips already woven r-safe
        let r2 = run_wake_pass(&store, &cands, "2026-12-23T00:00:00Z")?;
        assert_eq!(r2.skipped_already_woven, vec!["r-safe"]);

        // Scanner handles remaining unwoven r-pin cleanly
        let r3 = run_wake_pass_for_unwoven(&store, "2026-12-23T00:00:00Z")?;
        assert_eq!(r3.woven, vec!["r-pin"]);
        Ok(())
    })
    .unwrap();
}

#[test]
fn short_term_focus_bounds_auto_evicts_and_fails_loud_when_locked() {
    let db = BrainDb::open_in_memory().unwrap();
    db.with_conn(|conn| {
        let store = MemoryStore::new(conn);
        let mk = |id: &str, status: FocusSlotStatus, pinned: bool, ts: &str| FocusChunk {
            id: id.into(),
            label: format!("Chunk {id}"),
            pointer_or_seed: "→ long-term/patterns.md".into(),
            pinned,
            status,
            updated_at: ts.into(),
        };

        assert_eq!(DEFAULT_FOCUS_CAPACITY, 4);
        focus_upsert(&store, mk("c1", FocusSlotStatus::Completed, false, "2026-12-20T00:00:00Z"))?;
        focus_upsert(&store, mk("c2", FocusSlotStatus::Active, false, "2026-12-21T00:00:00Z"))?;
        focus_upsert(&store, mk("c3", FocusSlotStatus::Active, false, "2026-12-22T00:00:00Z"))?;
        focus_upsert(&store, mk("c4", FocusSlotStatus::Active, true, "2026-12-23T00:00:00Z"))?;

        // 5th chunk auto-evicts oldest non-pinned Completed slot (c1)
        let res = focus_upsert(&store, mk("c5", FocusSlotStatus::Active, false, "2026-12-23T01:00:00Z"))?;
        assert_eq!(res.evicted_id.as_deref(), Some("c1"));
        assert_eq!(focus_list(&store)?.len(), 4);

        // Now all 4 remaining slots are Active or pinned -> 6th chunk must FAIL LOUD
        let err = focus_upsert(&store, mk("c6", FocusSlotStatus::Active, false, "2026-12-23T02:00:00Z"));
        assert!(err.is_err());

        // Cannot evict pinned slot directly
        assert!(focus_evict(&store, "c4").is_err());
        // Updating existing slot in-place succeeds even at capacity
        focus_upsert(&store, mk("c5", FocusSlotStatus::Superseded, false, "2026-12-23T03:00:00Z"))?;
        // Now 6th chunk auto-evicts superseded c5
        let res2 = focus_upsert(&store, mk("c6", FocusSlotStatus::Active, false, "2026-12-23T04:00:00Z"))?;
        assert_eq!(res2.evicted_id.as_deref(), Some("c5"));
        Ok(())
    })
    .unwrap();
}
