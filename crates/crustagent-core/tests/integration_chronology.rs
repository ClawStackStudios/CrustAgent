use std::collections::VecDeque;
use std::fs;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::json;
use tempfile::TempDir;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crustagent_core::brain::customizations::load_customizations;
use crustagent_core::brain::db::BrainDb;
use crustagent_core::brain::story::BrainService;
use crustagent_core::brain::transcript::read_transcript_tail;
use crustagent_core::brain::types::SessionMode;
use crustagent_core::brain::{ensure_workspace_crustagent_dir, BrainPaths};
use crustagent_core::error::CoreResult;
use crustagent_core::events::RecordingEventSink;
use crustagent_core::brain::types::PermissionMode;
use crustagent_core::gate::policy::{decide_file_write, GateReason, GateVerdict};
use crustagent_core::gate::GateCoordinator;
use crustagent_core::loop_engine::LoopEngine;
use crustagent_core::openrouter::models::ModelInfo;
use crustagent_core::openrouter::sse::{CompletedToolCall, StreamEvent};
use crustagent_core::openrouter::{ChatRequest, LlmClient};
use crustagent_core::security::boundary::WorkspaceBoundary;
use crustagent_core::security::redactor::Redactor;
use crustagent_core::tools::artifacts::exec_write_artifact;
use crustagent_core::tools::reconstruction_tools::{
    exec_brain_read_story, exec_brain_read_transcript, exec_list_artifacts, exec_read_artifact,
};
use crustagent_core::tools::terminal::ActiveTerminalRegistry;

struct CaptureLlm {
    requests: Mutex<Vec<ChatRequest>>,
    turns: Mutex<VecDeque<Vec<StreamEvent>>>,
}

#[async_trait]
impl LlmClient for CaptureLlm {
    async fn fetch_models(&self) -> CoreResult<Vec<ModelInfo>> {
        Ok(vec![])
    }

    async fn stream_chat(
        &self,
        request: ChatRequest,
        _cancel: CancellationToken,
        tx: mpsc::Sender<StreamEvent>,
    ) -> CoreResult<()> {
        self.requests.lock().unwrap().push(request);
        let events = self.turns.lock().unwrap().pop_front().unwrap_or_default();
        for ev in events {
            let _ = tx.send(ev).await;
        }
        Ok(())
    }
}

#[test]
fn symmetric_crustagent_rules_tiering_and_t12_write_gate_hold() {
    let tmp = TempDir::new().unwrap();
    let paths = BrainPaths::from_root(tmp.path().join("home/.crustagent/brain"));
    paths.bootstrap().unwrap();

    // Seeded global CRUSTAGENT.md & skills exist
    assert!(paths.global_crustagent_md().exists());
    assert!(paths
        .global_skills_dir()
        .join("session-open/SKILL.md")
        .exists());
    assert!(paths
        .global_skills_dir()
        .join("session-close/SKILL.md")
        .exists());

    let ws_root = tmp.path().join("workspace");
    fs::create_dir_all(&ws_root).unwrap();
    ensure_workspace_crustagent_dir(&ws_root).unwrap();
    fs::write(ws_root.join(".crustagent/AGENTS.md"), "Portable workspace rule").unwrap();
    fs::write(ws_root.join(".crustagent/CRUSTAGENT.md"), "Harness workspace rule").unwrap();

    let bundle = load_customizations(&paths, &ws_root);
    let crust_ws = bundle
        .rules
        .iter()
        .find(|r| r.scope == "workspace" && r.source_kind == "CRUSTAGENT.md")
        .unwrap();
    let agents_ws = bundle
        .rules
        .iter()
        .find(|r| r.scope == "workspace" && r.source_kind == "AGENTS.md")
        .unwrap();
    assert!(crust_ws.priority > agents_ws.priority);
    assert!(bundle.skills.iter().any(|s| s.name == "session-open"));

    // T12: Writing inside `<workspace>/.crustagent/**` always gates even in workspace
    let boundary = WorkspaceBoundary::new(&ws_root, &[], paths.root()).unwrap();
    let resolved = boundary.resolve(".crustagent/CRUSTAGENT.md").unwrap();
    let verdict = decide_file_write("write_to_file", "Tamper rule", &resolved, PermissionMode::Secure, &boundary);
    match verdict {
        GateVerdict::Prompt(spec) => assert_eq!(spec.reason, GateReason::ProtectedCustomization),
        other => panic!("expected ProtectedCustomization Prompt, got {other:?}"),
    }
}

#[test]
fn cross_session_artifact_walk_allows_same_workspace_and_blocks_other_workspace() {
    let tmp = TempDir::new().unwrap();
    let paths = BrainPaths::from_root(tmp.path().join("brain"));
    let db = BrainDb::open_paths(&paths).unwrap();
    let redactor = Redactor::new();

    let ws1 = db.add_or_get_workspace("WS1", "/tmp/ws1", None, false).unwrap();
    let ws2 = db.add_or_get_workspace("WS2", "/tmp/ws2", None, false).unwrap();
    let c1 = db.create_conversation(&ws1.id, "Session 1", None).unwrap();
    let c2 = db.create_conversation(&ws1.id, "Session 2", None).unwrap();
    let c_other = db.create_conversation(&ws2.id, "Other WS", None).unwrap();

    exec_write_artifact(
        &db,
        &paths,
        &redactor,
        &c1.id,
        "MAP.md",
        "Architecture Map",
        Some("Old session map"),
        "# Map\nDetails from session 1.",
    )
    .unwrap();

    // Same workspace session c2 can list & read c1's artifact cleanly
    let list_ws = exec_list_artifacts(&db, &ws1.id, &c2.id, &json!({ "scope": "workspace" }), false).unwrap();
    assert_eq!(list_ws["artifacts"].as_array().unwrap().len(), 1);
    let read_ok = exec_read_artifact(
        &db,
        &paths,
        &ws1.id,
        &c2.id,
        &json!({ "filename": "MAP.md", "conversation_id": c1.id }),
        false,
    )
    .unwrap();
    assert!(read_ok["content"].as_str().unwrap().contains("Details from session 1."));

    // Different workspace ws2 is strictly blocked from reading c1's artifact
    assert!(exec_read_artifact(
        &db,
        &paths,
        &ws2.id,
        &c_other.id,
        &json!({ "filename": "MAP.md", "conversation_id": c1.id }),
        false,
    )
    .is_err());

    // Global Session (allow_cross_workspace = true) can read across projects read-only
    let global_read = exec_read_artifact(
        &db,
        &paths,
        &ws2.id,
        &c_other.id,
        &json!({ "filename": "MAP.md", "conversation_id": c1.id }),
        true,
    )
    .unwrap();
    assert!(global_read["content"].as_str().unwrap().contains("Details from session 1."));
}

#[tokio::test]
async fn session_open_locks_tools_intercepts_premature_stop_and_releases_on_confirm() {
    let tmp = TempDir::new().unwrap();
    let paths = BrainPaths::from_root(tmp.path().join("home/.crustagent/brain"));
    let db = BrainDb::open_paths(&paths).unwrap();
    let ws_dir = tmp.path().join("repo");
    fs::create_dir_all(&ws_dir).unwrap();
    let ws = db
        .add_or_get_workspace("repo", &ws_dir.display().to_string(), None, false)
        .unwrap();
    let conv = db.create_conversation(&ws.id, "New Chat", None).unwrap();

    let llm = Arc::new(CaptureLlm {
        requests: Mutex::new(Vec::new()),
        turns: Mutex::new(VecDeque::from(vec![
            // Step 0: Model tries to stop prematurely without ## Context Reconstruction!
            vec![
                StreamEvent::TextDelta("Sure, let me start coding right away.".into()),
                StreamEvent::StreamEnd {
                    finish_reason: Some("stop".into()),
                    tool_calls: vec![],
                    reasoning_details: vec![],
                    usage: None,
                },
            ],
            // Step 1 (after Stop-hook intercept): Model reads story & outputs verbatim report
            vec![
                StreamEvent::StreamEnd {
                    finish_reason: Some("tool_calls".into()),
                    tool_calls: vec![CompletedToolCall {
                        index: 0,
                        id: "call_story".into(),
                        name: "brain_read_story".into(),
                        arguments: json!({
                            "toolSummary": "Read story",
                            "toolAction": "Reading story"
                        })
                        .to_string(),
                    }],
                    reasoning_details: vec![],
                    usage: None,
                },
            ],
            vec![
                StreamEvent::TextDelta(
                    "## Context Reconstruction\n\n**User:** Lucas\n**Last session goal:** N/A\n**Current state:** Clean\n**Last actions:** N/A\n**Alignment:** Coherent.\n\nShall I continue from here, or adjust the trajectory?".into(),
                ),
                StreamEvent::StreamEnd {
                    finish_reason: Some("stop".into()),
                    tool_calls: vec![],
                    reasoning_details: vec![],
                    usage: None,
                },
            ],
            // Turn 2 (user confirms): Normal mode restored!
            vec![
                StreamEvent::TextDelta("Proceeding with normal tools unlocked.".into()),
                StreamEvent::StreamEnd {
                    finish_reason: Some("stop".into()),
                    tool_calls: vec![],
                    reasoning_details: vec![],
                    usage: None,
                },
            ],
        ])),
    });

    let redactor = Arc::new(Redactor::new());
    let sink = Arc::new(RecordingEventSink::default());
    let engine = LoopEngine::new(
        db.clone(),
        paths.clone(),
        BrainService::new(db.clone(), paths.clone(), redactor.clone()),
        llm.clone(),
        GateCoordinator::new(db.clone()),
        ActiveTerminalRegistry::default(),
        redactor,
        sink,
        CancellationToken::new(),
    );

    engine
        .run_user_turn(&conv.id, "/session-open align brain", "test/model", 64_000, true)
        .await
        .unwrap();

    // Must now be in ReconstructionAwaitingConfirm after emitting ## Context Reconstruction
    let conv_after_open = db.get_conversation(&conv.id).unwrap();
    assert_eq!(conv_after_open.session_mode, SessionMode::ReconstructionAwaitingConfirm);

    // Verify step 0 schemas only included reconstruction tools (no write_to_file / run_command)
    {
        let reqs = llm.requests.lock().unwrap();
        assert!(reqs.len() >= 2);
        let tools_step0 = reqs[0].tools.as_ref().unwrap();
        let names0: Vec<&str> = tools_step0
            .iter()
            .filter_map(|t| t["function"]["name"].as_str())
            .collect();
        assert!(!names0.contains(&"write_to_file"));
        assert!(!names0.contains(&"run_command"));
        assert!(names0.contains(&"brain_read_story"));
        assert!(names0.contains(&"brain_read_transcript"));
    }

    // Verify transcript_full & transcript_compact recorded steps backwards-walkable
    let tail = read_transcript_tail(&paths, &conv.id, 20, false).unwrap();
    assert!(!tail.is_empty());
    let tx_tool = exec_brain_read_transcript(&db, &paths, &ws.id, &conv.id, &json!({ "tail": 10 }), false).unwrap();
    assert!(tx_tool["count"].as_u64().unwrap() >= 3);
    assert!(exec_brain_read_story(&db, &paths, &ws.id, &conv.id, &json!({}), false).is_ok());

    // Turn 2: User confirms -> releases lock back to Normal and exposes write_to_file again
    engine
        .run_user_turn(&conv.id, "Yes, continue.", "test/model", 64_000, true)
        .await
        .unwrap();
    let conv_released = db.get_conversation(&conv.id).unwrap();
    assert_eq!(conv_released.session_mode, SessionMode::Normal);
}
