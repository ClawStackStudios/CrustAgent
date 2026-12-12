use std::collections::VecDeque;
use std::fs;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use serde_json::json;
use tempfile::TempDir;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crustagent_core::brain::db::BrainDb;
use crustagent_core::brain::story::{BrainService, BrainTarget, ReflectUpdate};
use crustagent_core::brain::types::{BrainEntryStatus, BrainTier};
use crustagent_core::brain::BrainPaths;
use crustagent_core::error::CoreResult;
use crustagent_core::events::RecordingEventSink;
use crustagent_core::gate::{GateCoordinator, GateDecision};
use crustagent_core::loop_engine::LoopEngine;
use crustagent_core::openrouter::models::ModelInfo;
use crustagent_core::openrouter::sse::{CompletedToolCall, StreamEvent, TokenUsage};
use crustagent_core::openrouter::{ChatRequest, LlmClient};
use crustagent_core::security::redactor::Redactor;
use crustagent_core::tools::terminal::ActiveTerminalRegistry;

struct ScriptedLlm {
    turns: Mutex<VecDeque<Vec<StreamEvent>>>,
}

#[async_trait]
impl LlmClient for ScriptedLlm {
    async fn fetch_models(&self) -> CoreResult<Vec<ModelInfo>> {
        Ok(vec![])
    }

    async fn stream_chat(
        &self,
        _request: ChatRequest,
        _cancel: CancellationToken,
        tx: mpsc::Sender<StreamEvent>,
    ) -> CoreResult<()> {
        let events = self.turns.lock().unwrap().pop_front().unwrap_or_default();
        for ev in events {
            let _ = tx.send(ev).await;
        }
        Ok(())
    }
}

#[test]
fn sqlite_pragmas_permissions_and_crash_recovery_hold() {
    let tmp = TempDir::new().unwrap();
    let paths = BrainPaths::from_root(tmp.path().join("brain"));
    let db = BrainDb::open_paths(&paths).unwrap();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let dir_mode = fs::metadata(paths.root()).unwrap().permissions().mode() & 0o777;
        let db_mode = fs::metadata(paths.db_path()).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700);
        assert_eq!(db_mode, 0o600);
    }

    db.with_conn(|conn| {
        let fk: i64 = conn.query_row("PRAGMA foreign_keys;", [], |r| r.get(0))?;
        let sd: i64 = conn.query_row("PRAGMA secure_delete;", [], |r| r.get(0))?;
        let jm: String = conn.query_row("PRAGMA journal_mode;", [], |r| r.get(0))?;
        assert_eq!(fk, 1);
        assert_eq!(sd, 1);
        assert_eq!(jm.to_ascii_lowercase(), "wal");
        Ok(())
    })
    .unwrap();

    // Crash recovery repairs dangling assistant tool_call_id lacking a tool response
    let ws = db.add_or_get_workspace("W", "/tmp/w", None, false).unwrap();
    let conv = db.create_conversation(&ws.id, "C", None).unwrap();
    db.append_message(
        &conv.id,
        "assistant",
        "",
        None,
        None,
        Some(r#"[{"id":"call_orphan","type":"function","function":{"name":"view_file","arguments":"{}"}}]"#),
        None,
        None,
        None,
        "complete",
    )
    .unwrap();

    let repaired = db.recover_interrupted_runs().unwrap();
    assert!(repaired >= 1);
    let msgs = db.list_messages(&conv.id, None).unwrap();
    assert_eq!(msgs.len(), 2);
    assert_eq!(msgs[1].role, "tool");
    assert_eq!(msgs[1].tool_call_id.as_deref(), Some("call_orphan"));
}

#[tokio::test]
async fn brain_story_round_trip_hard_delete_and_crash_recovery_prevent_resurrection() {
    let tmp = TempDir::new().unwrap();
    let paths = BrainPaths::from_root(tmp.path().join("brain"));
    let db = BrainDb::open_paths(&paths).unwrap();
    let svc = BrainService::new(db.clone(), paths.clone(), Arc::new(Redactor::new()));

    let ws = db.add_or_get_workspace("CrustAgent", "/tmp/ca", None, false).unwrap();
    let e1 = svc
        .append_story(&ws.id, None, "Traced boundary", "Canonicalizer holds.", BrainEntryStatus::Open, &[])
        .await
        .unwrap();
    let e2 = svc
        .append_story(&ws.id, None, "Stale guess", "Wrong assumption.", BrainEntryStatus::Open, &[])
        .await
        .unwrap();

    svc.reflect_story(
        &ws.id,
        &[ReflectUpdate {
            id: e1.id.clone(),
            summary: None,
            content: None,
            status: Some(BrainEntryStatus::Verified),
        }],
    )
    .await
    .unwrap();

    let p = svc
        .promote_entry(Some("CrustAgent"), Some(&e1.id), None, "Always canonicalize", "Resolve symlinks before ..")
        .await
        .unwrap();
    assert!(p.id.starts_with("pr_"));

    svc.forget_entry(BrainTier::Story, Some(&ws.id), &e2.id).await.unwrap();
    let md = svc.read_markdown(&BrainTarget::ProjectStory(ws.id.clone())).await.unwrap();
    assert!(md.contains("Traced boundary") && !md.contains("Stale guess"));

    // Crash simulation: dirty=1 with stale ghost entry on disk must NOT resurrect
    let key = BrainTarget::ProjectStory(ws.id.clone()).key();
    fs::write(
        paths.project_story_path(&ws.id),
        format!("{md}\n<!-- crustagent:entry id={} status=open created=now -->\n## [Open] Stale\n*now*\n\nGhost!\n<!-- /crustagent:entry -->\n", e2.id),
    )
    .unwrap();
    db.set_brain_file_state(&key, true, "stale").unwrap();

    let recovered = svc.read_markdown(&BrainTarget::ProjectStory(ws.id.clone())).await.unwrap();
    assert!(!recovered.contains("Ghost!"));
    assert_eq!(db.list_brain_entries(BrainTier::Story, Some(&ws.id)).unwrap().len(), 1);

    // Deleting workspace cascades Tier 1 while preserving Tier 2 global promoted
    db.delete_workspace(&ws.id).unwrap();
    assert_eq!(db.list_brain_entries(BrainTier::Promoted, None).unwrap().len(), 1);
}

#[tokio::test]
async fn react_loop_handles_read_gated_deny_and_synthetic_tool_closure() {
    let tmp = TempDir::new().unwrap();
    let ws_dir = tmp.path().join("repo");
    fs::create_dir_all(&ws_dir).unwrap();
    fs::write(ws_dir.join("hello.txt"), "hello world\n").unwrap();

    let paths = BrainPaths::from_root(tmp.path().join("brain"));
    let db = BrainDb::open_paths(&paths).unwrap();
    let redactor = Arc::new(Redactor::new());
    let brain = BrainService::new(db.clone(), paths.clone(), redactor.clone());
    let gate = GateCoordinator::new(db.clone());
    let sink = Arc::new(RecordingEventSink::default());
    let ws = db.add_or_get_workspace("repo", ws_dir.to_str().unwrap(), None, false).unwrap();
    let conv = db.create_conversation(&ws.id, "New Chat", None).unwrap();

    let step0 = vec![StreamEvent::StreamEnd {
        finish_reason: Some("tool_calls".into()),
        tool_calls: vec![
            CompletedToolCall {
                index: 0,
                id: "tc_1".into(),
                name: "view_file".into(),
                arguments: json!({"path":"hello.txt","toolSummary":"Read hello","toolAction":"Reading"}).to_string(),
            },
            CompletedToolCall {
                index: 1,
                id: "tc_2".into(),
                name: "run_command".into(),
                arguments: json!({"command":"echo hi","toolSummary":"Echo","toolAction":"Running"}).to_string(),
            },
            CompletedToolCall {
                index: 2,
                id: "tc_3".into(),
                name: "list_dir".into(),
                arguments: json!({"path":".","toolSummary":"List","toolAction":"Listing"}).to_string(),
            },
        ],
        reasoning_details: vec![],
        usage: Some(TokenUsage {
            prompt_tokens: 100,
            completion_tokens: 20,
            total_tokens: 120,
            reasoning_tokens: None,
        }),
    }];
    let step1 = vec![
        StreamEvent::TextDelta("Understood, skipping command.".into()),
        StreamEvent::StreamEnd {
            finish_reason: Some("stop".into()),
            tool_calls: vec![],
            reasoning_details: vec![],
            usage: None,
        },
    ];

    let engine = LoopEngine::new(
        db.clone(),
        paths,
        brain,
        Arc::new(ScriptedLlm {
            turns: Mutex::new(VecDeque::from([step0, step1])),
        }),
        gate.clone(),
        ActiveTerminalRegistry::default(),
        redactor,
        sink,
        CancellationToken::new(),
    );

    let gate_bg = gate.clone();
    let cid_bg = conv.id.clone();
    tokio::spawn(async move {
        for _ in 0..50 {
            if let Some(g) = gate_bg.list_pending_for_conversation(&cid_bg).first() {
                gate_bg
                    .resolve(&g.gate_id, GateDecision::Deny { reason: Some("Not now".into()) })
                    .unwrap();
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    });

    engine
        .run_user_turn(&conv.id, "Check hello and echo", "test/model", 100_000, true)
        .await
        .unwrap();

    let msgs = db.list_messages(&conv.id, None).unwrap();
    let tool_msgs: Vec<_> = msgs.iter().filter(|m| m.role == "tool").collect();
    assert_eq!(tool_msgs.len(), 3);
    assert!(tool_msgs[0].content.contains("hello world"));
    assert!(tool_msgs[1].content.contains("Not now"));
    assert!(tool_msgs[2].content.contains("skipped"));
    assert_eq!(msgs.last().unwrap().content, "Understood, skipping command.");
}

#[tokio::test]
async fn web_permission_rules_default_gate_always_deny_and_upsert_precedence() {
    use crustagent_core::gate::policy::{decide_web_fetch, GateReason, GateVerdict};
    use crustagent_core::security::web_policy::{parse_and_validate_https_url, WebRuleAction};

    let db = BrainDb::open_in_memory().unwrap();
    let ws = db.add_or_get_workspace("repo", "/tmp/web-test-ws", None, false).unwrap();
    let coord = GateCoordinator::new(db.clone());
    let target = parse_and_validate_https_url("https://docs.rs/reqwest/latest/").unwrap();

    // 1. Default (no rules): must prompt with allow_site_options = true
    let rules = db.list_web_permission_rules(Some(&ws.id)).unwrap();
    assert!(rules.is_empty());
    let spec = match decide_web_fetch("web_fetch", "Fetch docs", &target, &rules) {
        GateVerdict::Prompt(s) => s,
        other => panic!("expected Prompt, got {other:?}"),
    };
    assert_eq!(spec.reason, GateReason::WebFetch);
    assert!(spec.allow_site_options);
    assert_eq!(spec.suggested_site.as_deref(), Some("docs.rs"));

    // 2. Resolving with AlwaysDenySite persists global deny rule & rejects unrelated host patterns
    let coord_bg = coord.clone();
    let (_, decision) = coord
        .request_approval(
            ws.id.clone(),
            "conv_web".into(),
            "turn1".into(),
            "tr1".into(),
            Some(target.normalized_url.clone()),
            spec,
            CancellationToken::new(),
            move |snap| {
                let gid = snap.gate_id.clone();
                let c = coord_bg.clone();
                tokio::spawn(async move {
                    // Unrelated site pattern must be rejected by server-side validation
                    assert!(c
                        .resolve(
                            &gid,
                            GateDecision::AlwaysAllowSite {
                                pattern: "evil.com".into()
                            }
                        )
                        .is_err());
                    // Wait: resolve() removed entry on first call, so test valid flow on fresh gate below
                });
            },
        )
        .await
        .unwrap_or_else(|_| ("x".into(), GateDecision::Deny { reason: None }));
    let _ = decision;

    // Fresh gate: resolve with AlwaysDenySite("docs.rs") -> persists deny rule
    let spec2 = match decide_web_fetch("web_fetch", "Fetch docs", &target, &[]) {
        GateVerdict::Prompt(s) => s,
        other => panic!("expected Prompt, got {other:?}"),
    };
    let coord_bg2 = coord.clone();
    let (_, dec2) = coord
        .request_approval(
            ws.id.clone(),
            "conv_web".into(),
            "turn2".into(),
            "tr2".into(),
            Some(target.normalized_url.clone()),
            spec2,
            CancellationToken::new(),
            move |snap| {
                let gid = snap.gate_id.clone();
                let c = coord_bg2.clone();
                tokio::spawn(async move {
                    c.resolve(
                        &gid,
                        GateDecision::AlwaysDenySite {
                            pattern: "docs.rs".into(),
                        },
                    )
                    .unwrap();
                });
            },
        )
        .await
        .unwrap();
    assert!(matches!(dec2, GateDecision::AlwaysDenySite { .. }));

    // 3. Subsequent check hard-denies without prompting
    let rules_after_deny = db.list_web_permission_rules(Some(&ws.id)).unwrap();
    assert_eq!(rules_after_deny.len(), 1);
    assert!(matches!(
        decide_web_fetch("web_fetch", "Fetch docs", &target, &rules_after_deny),
        GateVerdict::HardDeny { .. }
    ));

    // 4. Upserting docs.rs to Allow replaces deny cleanly -> AutoAllow
    db.upsert_web_permission_rule(None, WebRuleAction::Allow, "https://DOCS.RS/")
        .unwrap();
    let rules_allow = db.list_web_permission_rules(Some(&ws.id)).unwrap();
    assert_eq!(rules_allow.len(), 1);
    assert!(matches!(
        decide_web_fetch("web_fetch", "Fetch docs", &target, &rules_allow),
        GateVerdict::AutoAllow
    ));

    // 5. Adding specific path deny overrides host allow (Deny beats Allow)
    db.upsert_web_permission_rule(None, WebRuleAction::Deny, "docs.rs/reqwest")
        .unwrap();
    let rules_both = db.list_web_permission_rules(Some(&ws.id)).unwrap();
    assert!(matches!(
        decide_web_fetch("web_fetch", "Fetch docs", &target, &rules_both),
        GateVerdict::HardDeny { .. }
    ));
}

