use crate::brain::db::BrainDb;
use crate::memory::lifecycle::{
    cue_recover, dream_nrem_rem, forget_silence, promote_to_ltm, story_encode, wake_triage,
    ForgetOutcome, StoryEncodeInput, WakeDecision, WakeOutcome,
};
use crate::memory::store::MemoryStore;
use crate::memory::types::{
    MemoryRegister, MemoryTier, MemoryValence, RetrievalState, SourceOrigin,
};

#[test]
fn story_encode_and_dream_cooling_and_promotion_gate() {
    let db = BrainDb::open_in_memory().unwrap();
    db.with_conn(|conn| {
        let store = MemoryStore::new(conn);
        let s3 = story_encode(
            &store,
            StoryEncodeInput {
                id: Some("draft-s3".into()),
                workspace_id: None,
                conversation_id: Some("c1".into()),
                register: MemoryRegister::Story,
                source_origin: SourceOrigin::AgentSelf,
                title: "Channel Deadlock".into(),
                content: "Bounded mpsc deadlocked before concurrent drain.".into(),
                salience: 3,
                valence: MemoryValence::Negative,
                script_match: Some("novel".into()),
                anchor_path: Some("myStory.md".into()),
                now_rfc3339: Some("2026-09-01T00:00:00Z".into()),
            },
        )?;
        assert_eq!(s3.retrieval_state, RetrievalState::Hot);

        // Low-weight old node cools to Cold after >90 days
        let mut old = s3.clone();
        old.id = "draft-old".into();
        old.salience = 1;
        old.weight = 0.0;
        old.retrieval_state = RetrievalState::Warm;
        store.upsert_node(&old)?;

        // Weight >= 3 without shaped perspective goes into missing_shaped_ids
        let mut promo = s3.clone();
        promo.id = "promo-cand".into();
        promo.weight = 3.0;
        store.upsert_node(&promo)?;

        let report = dream_nrem_rem(&store, "2026-12-21T00:00:00Z")?;
        assert_eq!(report.cooled, 1);
        assert_eq!(report.missing_shaped_ids, vec!["promo-cand"]);
        assert_eq!(store.get_node("draft-old")?.unwrap().retrieval_state, RetrievalState::Cold);

        // Must fail loud if any shaped field is missing
        assert!(promote_to_ltm(&store, "promo-cand", "mech", "", "tax", "2026-12-21T00:00:00Z").is_err());

        let promoted = promote_to_ltm(
            &store,
            "promo-cand",
            "Concurrent drain prevents full-buffer deadlock.",
            "Unbounded channels.",
            "Two futures in tokio::join!.",
            "2026-12-21T00:00:00Z",
        )?;
        assert_eq!(promoted.tier, MemoryTier::Ltm);
        assert_eq!(promoted.retrieval_state, RetrievalState::Hot);
        Ok(())
    })
    .unwrap();
}

#[test]
fn wake_triage_blocks_pinned_and_parks_ifg_hold() {
    let db = BrainDb::open_in_memory().unwrap();
    db.with_conn(|conn| {
        let store = MemoryStore::new(conn);
        let mut target = story_encode(
            &store,
            StoryEncodeInput {
                id: Some("pinned-ltm".into()),
                workspace_id: None,
                conversation_id: None,
                register: MemoryRegister::Constraint,
                source_origin: SourceOrigin::Collaborative,
                title: "Trust Boundary".into(),
                content: "Never bypass agent gates.".into(),
                salience: 3,
                valence: MemoryValence::Positive,
                script_match: None,
                anchor_path: None,
                now_rfc3339: Some("2026-12-01T00:00:00Z".into()),
            },
        )?;
        target.pinned = true;
        target.retrieval_state = RetrievalState::Permastore;
        store.upsert_node(&target)?;

        let residue = story_encode(
            &store,
            StoryEncodeInput {
                id: Some("res-1".into()),
                workspace_id: None,
                conversation_id: None,
                register: MemoryRegister::DreamLearning,
                source_origin: SourceOrigin::AgentSelf,
                title: "Shortcut Hypothesis".into(),
                content: "Maybe merge user and agent endpoints.".into(),
                salience: 2,
                valence: MemoryValence::Mixed,
                script_match: None,
                anchor_path: None,
                now_rfc3339: Some("2026-12-01T00:00:00Z".into()),
            },
        )?;

        let blocked = wake_triage(
            &store,
            &residue.id,
            WakeDecision::Accommodate {
                target_id: target.id.clone(),
                note: "Try merging".into(),
            },
            "2026-12-21T00:00:00Z",
        )?;
        assert_eq!(blocked, WakeOutcome::BlockedByPinned { target_id: target.id });

        let parked = wake_triage(
            &store,
            &residue.id,
            WakeDecision::Park { awaiting_condition: "second failure".into() },
            "2026-12-21T00:00:00Z",
        )?;
        assert_eq!(parked, WakeOutcome::Parked { awaiting_condition: "second failure".into() });

        // Parked node MUST be immune to forget_silence
        let immune = forget_silence(&store, &residue.id, "abc1234", "2026-12-21T00:00:00Z")?;
        assert!(matches!(immune, ForgetOutcome::Immune { .. }));
        Ok(())
    })
    .unwrap();
}

#[test]
fn forget_silence_guards_and_transient_cue_recover() {
    let db = BrainDb::open_in_memory().unwrap();
    db.with_conn(|conn| {
        let store = MemoryStore::new(conn);
        let fresh = story_encode(
            &store,
            StoryEncodeInput {
                id: Some("fresh".into()),
                workspace_id: None,
                conversation_id: None,
                register: MemoryRegister::ActiveContext,
                source_origin: SourceOrigin::AgentSelf,
                title: "Fresh Baseline".into(),
                content: "Recent active baseline pointer.".into(),
                salience: 1,
                valence: MemoryValence::Neutral,
                script_match: None,
                anchor_path: None,
                now_rfc3339: Some("2026-12-20T00:00:00Z".into()),
            },
        )?;
        let old = story_encode(
            &store,
            StoryEncodeInput {
                id: Some("old-baseline".into()),
                workspace_id: None,
                conversation_id: None,
                register: MemoryRegister::ActiveContext,
                source_origin: SourceOrigin::AgentSelf,
                title: "Old Baseline 92c8829".into(),
                content: "Superseded baseline pointer tooling alignment.".into(),
                salience: 1,
                valence: MemoryValence::Neutral,
                script_match: None,
                anchor_path: Some("activeContext.md".into()),
                now_rfc3339: Some("2026-12-01T00:00:00Z".into()),
            },
        )?;

        assert!(matches!(
            forget_silence(&store, &fresh.id, "aec5797", "2026-12-21T00:00:00Z")?,
            ForgetOutcome::Immune { .. }
        ));
        assert_eq!(
            forget_silence(&store, &old.id, "aec5797", "2026-12-21T00:00:00Z")?,
            ForgetOutcome::Silenced { git_hash: "aec5797".into() }
        );

        // Normal search NEVER returns silent engram
        assert!(store.search_fts("92c8829", 5)?.is_empty());

        // Explicit cue recovery returns transient hit with git_hash and leaves it silent
        let recovered = cue_recover(&store, "92c8829", 5)?;
        assert_eq!(recovered.len(), 1);
        assert!(recovered[0].transient);
        assert_eq!(recovered[0].git_hash.as_deref(), Some("aec5797"));
        assert_eq!(store.get_node(&old.id)?.unwrap().retrieval_state, RetrievalState::Silent);
        Ok(())
    })
    .unwrap();
}
