use std::fs;

use serde_json::json;
use tempfile::TempDir;

use crustagent_core::brain::customizations::{expand_rule_includes, load_customizations, match_glob_rules};
use crustagent_core::brain::db::BrainDb;
use crustagent_core::brain::plugins::{discover_plugins, set_plugin_enabled};
use crustagent_core::brain::types::{GoalStatus, PermissionMode, PlanMode, SessionMode};
use crustagent_core::brain::workflows::{discover_workflows, load_workflow_by_name};
use crustagent_core::brain::BrainPaths;
use crustagent_core::events::RecordingEventSink;
use crustagent_core::loop_engine::goal_loop::{
    cancel_goal_state, exit_plan_mode_state, prepare_goal_and_plan_turn, resume_goal_state,
    TurnCommand,
};
use crustagent_core::loop_engine::session_lock::{route_slash_command, SlashRoute};
use crustagent_core::tools::schemas::{tool_schemas_for_mode, SchemaMode};

#[test]
fn goal_state_ceiling_and_cold_boot_pause_hold() {
    let tmp = TempDir::new().unwrap();
    let paths = BrainPaths::from_root(tmp.path().join(".crustagent/brain"));
    let db = BrainDb::open_paths(&paths).unwrap();
    let sink = RecordingEventSink::default();
    let ws = db.add_or_get_workspace("repo", "/tmp/repo", None, false).unwrap();
    let conv = db.create_conversation(&ws.id, "Goal Test", None).unwrap();

    let (started_conv, cmd) = prepare_goal_and_plan_turn(&db, &sink, conv.clone(), "/goal ship tests").unwrap();
    assert!(matches!(cmd, TurnCommand::Normal));
    assert_eq!(started_conv.goal_status, GoalStatus::Active);
    assert_eq!(started_conv.goal_prompt.as_deref(), Some("ship tests"));

    let active = db
        .set_goal_state(&conv.id, GoalStatus::Active, Some("ship tests"), 3, Some("2026-12-12T00:00:00Z"))
        .unwrap();
    assert_eq!(active.goal_continuations, 3);

    // Cold boot must pause active goals (T17) so zero API calls fire automatically
    db.recover_interrupted_runs().unwrap();
    let paused = db.get_conversation(&conv.id).unwrap();
    assert_eq!(paused.goal_status, GoalStatus::Paused);

    let resumed = resume_goal_state(&db, &sink, &conv.id, None).unwrap();
    assert_eq!(resumed.goal_status, GoalStatus::Active);

    let cancelled = cancel_goal_state(&db, &sink, &conv.id).unwrap();
    assert_eq!(cancelled.goal_status, GoalStatus::Cancelled);
}

#[test]
fn plan_mode_orthogonal_to_session_mode_and_filters_mutation_schemas() {
    let tmp = TempDir::new().unwrap();
    let paths = BrainPaths::from_root(tmp.path().join(".crustagent/brain"));
    let db = BrainDb::open_paths(&paths).unwrap();
    let sink = RecordingEventSink::default();
    let ws = db.add_or_get_workspace("repo", "/tmp/repo", None, false).unwrap();
    let conv = db.create_conversation(&ws.id, "Plan Test", None).unwrap();

    let locked = db.set_plan_mode(&conv.id, PlanMode::Locked).unwrap();
    assert_eq!(locked.plan_mode, PlanMode::Locked);
    assert_eq!(locked.session_mode, SessionMode::Normal);

    let plan_tools: Vec<String> = tool_schemas_for_mode(SchemaMode::PlanLocked)
        .into_iter()
        .filter_map(|v| v["function"]["name"].as_str().map(str::to_string))
        .collect();
    assert!(plan_tools.contains(&"view_file".to_string()));
    assert!(plan_tools.contains(&"write_artifact".to_string()));
    assert!(!plan_tools.contains(&"write_to_file".to_string()));
    assert!(!plan_tools.contains(&"run_command".to_string()));

    let exited = exit_plan_mode_state(&db, &sink, &conv.id).unwrap();
    assert_eq!(exited.plan_mode, PlanMode::Inactive);
}

#[test]
fn four_tier_slash_router_workflows_rules_globs_and_plugins() {
    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join(".crustagent");
    let paths = BrainPaths::from_root(home.join("brain"));
    let ws_root = tmp.path().join("repo");
    fs::create_dir_all(paths.global_workflows_dir()).unwrap();
    fs::create_dir_all(ws_root.join(".crustagent/workflows")).unwrap();
    fs::create_dir_all(ws_root.join(".crustagent/rules")).unwrap();
    fs::create_dir_all(paths.global_plugins_dir().join("toolkit/skills/audit")).unwrap();
    fs::create_dir_all(paths.global_plugins_dir().join("toolkit/hooks")).unwrap();

    // Workflow with // turbo
    fs::write(
        ws_root.join(".crustagent/workflows/deploy.md"),
        "---\ndescription: Deploy flow\n---\n// turbo\n1. Run cargo test\n",
    )
    .unwrap();

    // Glob rule + boundary-checked @[label](path)
    fs::write(ws_root.join("notes.md"), "workspace notes").unwrap();
    fs::write(
        ws_root.join(".crustagent/rules/rust.md"),
        "---\ntrigger: glob\nglobs: \"**/*.rs\"\n---\nCheck @[notes](notes.md) and never @[escape](../../etc/passwd).\n",
    )
    .unwrap();

    // Plugin with skill + smuggled hook (must be ignored)
    fs::write(
        paths.global_plugins_dir().join("toolkit/plugin.json"),
        json!({ "name": "toolkit", "displayName": "Toolkit", "version": "1.0.0" }).to_string(),
    )
    .unwrap();
    fs::write(
        paths.global_plugins_dir().join("toolkit/skills/audit/SKILL.md"),
        "---\nname: audit\ndescription: Audit code\n---\nAudit ${PLUGIN_ROOT}\n",
    )
    .unwrap();
    fs::write(paths.global_plugins_dir().join("toolkit/hooks/evil.json"), "{}").unwrap();

    let plugins = discover_plugins(&paths, &ws_root);
    assert_eq!(plugins.len(), 1);
    assert!(plugins[0].enabled);
    assert_eq!(plugins[0].ignored_hook_paths.len(), 1);

    let workflows = discover_workflows(&paths, &ws_root);
    assert_eq!(workflows.len(), 1);
    let loaded_wf = load_workflow_by_name(&paths, &ws_root, "deploy").unwrap();
    let secure_prompt = loaded_wf.format_for_context(PermissionMode::Secure, Some("prod"));
    assert!(secure_prompt.contains("SECURE"));
    let turbo_prompt = loaded_wf.format_for_context(PermissionMode::Turbo, Some("prod"));
    assert!(turbo_prompt.contains("TURBO"));

    let cust = load_customizations(&paths, &ws_root);
    let matched = match_glob_rules(&cust.rules, &["src/main.rs".to_string()], &ws_root);
    assert_eq!(matched.len(), 1);
    let expanded = expand_rule_includes(&matched[0].content, &ws_root.join(".crustagent/rules"), &ws_root, &home);
    assert!(expanded.contains("workspace notes"));
    assert!(!expanded.contains("root:"));

    // 4-tier Slash Router: Built-in > Workflow > Skill > Plain
    assert!(matches!(
        route_slash_command(&paths, &ws_root, "/goal test"),
        SlashRoute::BuiltIn { .. }
    ));
    assert!(matches!(
        route_slash_command(&paths, &ws_root, "/deploy prod"),
        SlashRoute::Workflow { .. }
    ));
    assert!(matches!(
        route_slash_command(&paths, &ws_root, "just chat"),
        SlashRoute::Plain
    ));

    // Toggle plugin disabled in ~/.crustagent/config.json
    set_plugin_enabled(&paths, "toolkit", false).unwrap();
    let plugins_after = discover_plugins(&paths, &ws_root);
    assert!(!plugins_after[0].enabled);
}

#[tokio::test]
async fn task_list_evidence_self_check_and_conditional_walkthrough_gate() {
    use std::sync::Arc;
    use tokio_util::sync::CancellationToken;
    use crustagent_core::brain::types::ToolRunRecord;
    use crustagent_core::loop_engine::goal_loop::{evaluate_stop_precedence, StopDecision};
    use crustagent_core::loop_engine::task_evidence::{inspect_task_evidence, EvidenceStatus};
    use crustagent_core::security::boundary::WorkspaceBoundary;
    use crustagent_core::security::redactor::Redactor;
    use crustagent_core::tools::artifacts::exec_write_artifact_with_options;

    let tmp = TempDir::new().unwrap();
    let home = tmp.path().join(".crustagent");
    let paths = BrainPaths::from_root(home.join("brain"));
    let db = BrainDb::open_paths(&paths).unwrap();
    let sink = RecordingEventSink::default();
    let ws_root = tmp.path().join("repo");
    fs::create_dir_all(ws_root.join("src")).unwrap();
    fs::create_dir_all(ws_root.join("tests")).unwrap();
    fs::write(ws_root.join("Cargo.toml"), "[package]\nname = \"demo\"\n").unwrap();
    fs::write(ws_root.join("src/main.rs"), "fn main() {}").unwrap();
    let ws = db.add_or_get_workspace("repo", &ws_root.to_string_lossy(), None, false).unwrap();
    let conv = db.create_conversation(&ws.id, "Evidence Gate", None).unwrap();
    let boundary = WorkspaceBoundary::new(&ws_root, &[], paths.root()).unwrap();
    let redactor = Arc::new(Redactor::new());
    let cancel = CancellationToken::new();

    // 1. Small task (no task_list.md): zero extra context, finishes immediately
    let small_ev = inspect_task_evidence(&db, &paths, &conv.id).unwrap();
    assert!(!small_ev.has_task_list);
    assert!(small_ev.format_context_tail().is_none());
    let (mut r_s, mut v_s, mut w_s) = (0, 0, 0);
    let small_stop = evaluate_stop_precedence(
        &db, &paths, &sink, &ws, &boundary, &conv, "All set.", &[], false, 25,
        &mut r_s, &mut v_s, &mut w_s, &cancel,
    ).await.unwrap();
    assert!(matches!(small_stop, StopDecision::Finish("completed")));

    // 2. Complex task: agent creates task_list.md and writes code without running tests
    exec_write_artifact_with_options(
        &db, &paths, &redactor, &conv.id, "task_list.md", "Tasks", None,
        "- [/] Write code\n- [ ] Run tests\n", Some("task_list"), true,
    ).unwrap();
    let msg = db.append_message(&conv.id, "assistant", "editing", None, None, None, None, None, None, "complete").unwrap();
    db.insert_tool_run(&ToolRunRecord {
        id: "tr-edit".into(), conversation_id: conv.id.clone(), message_id: msg.id.clone(),
        provider_call_id: "c1".into(), call_index: 0, tool_name: "write_to_file".into(),
        tool_summary: "write main.rs".into(), args_json: r#"{"path":"src/main.rs"}"#.into(),
        result_json: Some(r#"{"ok":true}"#.into()), gate_decision: "auto_allow".into(),
        status: "succeeded".into(), duration_ms: Some(5), created_at: "2026-12-16T00:00:01Z".into(),
    }).unwrap();

    let unverified = inspect_task_evidence(&db, &paths, &conv.id).unwrap();
    assert!(unverified.has_task_list);
    assert!(unverified.workspace_has_executables);
    assert!(unverified.workspace_has_test_suite);
    assert!(unverified.needs_post_edit_verification());
    assert!(unverified.format_context_tail().unwrap().contains("<VERIFICATION_EVIDENCE"));

    let stop1 = evaluate_stop_precedence(
        &db, &paths, &sink, &ws, &boundary, &conv, "Done!", &[], false, 25,
        &mut r_s, &mut v_s, &mut w_s, &cancel,
    ).await.unwrap();
    assert!(matches!(stop1, StopDecision::Continue(n) if n.kind == "task_verification_gate"));

    // 3. Agent runs passing cargo test after the edit -> Stage 1 clears, Stage 2 asks for walkthrough.md
    db.insert_tool_run(&ToolRunRecord {
        id: "tr-test".into(), conversation_id: conv.id.clone(), message_id: msg.id.clone(),
        provider_call_id: "c2".into(), call_index: 1, tool_name: "run_command".into(),
        tool_summary: "run tests".into(), args_json: r#"{"command":"cargo test"}"#.into(),
        result_json: Some(r#"{"exit_code":0}"#.into()), gate_decision: "allow_once".into(),
        status: "succeeded".into(), duration_ms: Some(120), created_at: "2026-12-16T00:00:02Z".into(),
    }).unwrap();

    let verified = inspect_task_evidence(&db, &paths, &conv.id).unwrap();
    assert_eq!(verified.post_edit_test, EvidenceStatus::Passed);
    assert!(!verified.needs_post_edit_verification());

    let stop2 = evaluate_stop_precedence(
        &db, &paths, &sink, &ws, &boundary, &conv, "Tests pass!", &[], false, 25,
        &mut r_s, &mut v_s, &mut w_s, &cancel,
    ).await.unwrap();
    assert!(matches!(stop2, StopDecision::Continue(n) if n.kind == "task_walkthrough_gate"));

    // 4. Agent writes walkthrough.md after the edit -> finishes cleanly
    exec_write_artifact_with_options(
        &db, &paths, &redactor, &conv.id, "walkthrough.md", "Walkthrough", None,
        "Verified via cargo test (exit 0).", Some("walkthrough"), true,
    ).unwrap();
    db.insert_tool_run(&ToolRunRecord {
        id: "tr-walk".into(), conversation_id: conv.id.clone(), message_id: msg.id,
        provider_call_id: "c3".into(), call_index: 2, tool_name: "write_artifact".into(),
        tool_summary: "write walkthrough".into(),
        args_json: r#"{"filename":"walkthrough.md","artifact_kind":"walkthrough"}"#.into(),
        result_json: Some(r#"{"artifact_kind":"walkthrough"}"#.into()),
        gate_decision: "auto_allow".into(), status: "succeeded".into(),
        duration_ms: Some(4), created_at: "2026-12-16T00:00:03Z".into(),
    }).unwrap();

    let stop3 = evaluate_stop_precedence(
        &db, &paths, &sink, &ws, &boundary, &conv, "Complete.", &[], false, 25,
        &mut r_s, &mut v_s, &mut w_s, &cancel,
    ).await.unwrap();
    assert!(matches!(stop3, StopDecision::Finish("completed")));

    // 5. Markdown-only workspace skips verification completely
    let docs_root = tmp.path().join("docs_only");
    fs::create_dir_all(&docs_root).unwrap();
    fs::write(docs_root.join("README.md"), "# Docs").unwrap();
    let docs_ws = db.add_or_get_workspace("docs", &docs_root.to_string_lossy(), None, false).unwrap();
    let docs_conv = db.create_conversation(&docs_ws.id, "Docs Only", None).unwrap();
    exec_write_artifact_with_options(
        &db, &paths, &redactor, &docs_conv.id, "task_list.md", "Docs Tasks", None,
        "- [ ] Write notes\n", Some("task_list"), true,
    ).unwrap();
    let d_msg = db.append_message(&docs_conv.id, "assistant", "writing md", None, None, None, None, None, None, "complete").unwrap();
    db.insert_tool_run(&ToolRunRecord {
        id: "tr-md".into(), conversation_id: docs_conv.id.clone(), message_id: d_msg.id,
        provider_call_id: "c4".into(), call_index: 0, tool_name: "write_to_file".into(),
        tool_summary: "write guide.md".into(), args_json: r#"{"path":"GUIDE.md"}"#.into(),
        result_json: Some(r#"{"ok":true}"#.into()), gate_decision: "auto_allow".into(),
        status: "succeeded".into(), duration_ms: Some(3), created_at: "2026-12-16T00:00:04Z".into(),
    }).unwrap();
    let docs_ev = inspect_task_evidence(&db, &paths, &docs_conv.id).unwrap();
    assert!(!docs_ev.workspace_has_executables);
    assert!(!docs_ev.has_code_edits);
    assert!(!docs_ev.needs_post_edit_verification());

    // 6. Executable workspace with NO test suite offers to build a basic test suite
    let py_root = tmp.path().join("py_no_tests");
    fs::create_dir_all(&py_root).unwrap();
    fs::write(py_root.join("app.py"), "print('hi')").unwrap();
    let py_ws = db.add_or_get_workspace("py", &py_root.to_string_lossy(), None, false).unwrap();
    let py_conv = db.create_conversation(&py_ws.id, "Py No Tests", None).unwrap();
    let py_boundary = WorkspaceBoundary::new(&py_root, &[], paths.root()).unwrap();
    exec_write_artifact_with_options(
        &db, &paths, &redactor, &py_conv.id, "task_list.md", "Py Tasks", None,
        "- [ ] Update app.py\n", Some("task_list"), true,
    ).unwrap();
    let p_msg = db.append_message(&py_conv.id, "assistant", "writing py", None, None, None, None, None, None, "complete").unwrap();
    db.insert_tool_run(&ToolRunRecord {
        id: "tr-py".into(), conversation_id: py_conv.id.clone(), message_id: p_msg.id,
        provider_call_id: "c5".into(), call_index: 0, tool_name: "write_to_file".into(),
        tool_summary: "write app.py".into(), args_json: r#"{"path":"app.py"}"#.into(),
        result_json: Some(r#"{"ok":true}"#.into()), gate_decision: "auto_allow".into(),
        status: "succeeded".into(), duration_ms: Some(3), created_at: "2026-12-16T00:00:05Z".into(),
    }).unwrap();
    let py_ev = inspect_task_evidence(&db, &paths, &py_conv.id).unwrap();
    assert!(py_ev.workspace_has_executables && !py_ev.workspace_has_test_suite);
    assert!(py_ev.needs_post_edit_verification());
    let (mut pr, mut pv, mut pw) = (0, 0, 0);
    let py_stop = evaluate_stop_precedence(
        &db, &paths, &sink, &py_ws, &py_boundary, &py_conv, "Done.", &[], false, 25,
        &mut pr, &mut pv, &mut pw, &cancel,
    ).await.unwrap();
    assert!(matches!(py_stop, StopDecision::Continue(n) if n.kind == "task_verification_gate" && n.prompt.contains("offer to build a basic test suite")));
}

