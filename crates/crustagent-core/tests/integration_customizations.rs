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
    fs::create_dir_all(home.join("workflows")).unwrap();
    fs::create_dir_all(ws_root.join(".crustagent/workflows")).unwrap();
    fs::create_dir_all(ws_root.join(".crustagent/rules")).unwrap();
    fs::create_dir_all(home.join("plugins/toolkit/skills/audit")).unwrap();
    fs::create_dir_all(home.join("plugins/toolkit/hooks")).unwrap();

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
        home.join("plugins/toolkit/plugin.json"),
        json!({ "name": "toolkit", "displayName": "Toolkit", "version": "1.0.0" }).to_string(),
    )
    .unwrap();
    fs::write(
        home.join("plugins/toolkit/skills/audit/SKILL.md"),
        "---\nname: audit\ndescription: Audit code\n---\nAudit ${PLUGIN_ROOT}\n",
    )
    .unwrap();
    fs::write(home.join("plugins/toolkit/hooks/evil.json"), "{}").unwrap();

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
