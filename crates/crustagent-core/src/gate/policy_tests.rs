use super::*;
use std::fs;
use tempfile::TempDir;

#[test]
fn enforces_default_turbo_git_hooks_and_safety_floor_matrix() {
    let tmp = TempDir::new().unwrap();
    let ws = tmp.path().join("ws");
    let ext = tmp.path().join("ext");
    let out = tmp.path().join("out");
    let brain = tmp.path().join("brain");
    fs::create_dir_all(ws.join(".git/hooks")).unwrap();
    fs::create_dir_all(&ext).unwrap();
    fs::create_dir_all(&out).unwrap();
    fs::create_dir_all(&brain).unwrap();

    let b = WorkspaceBoundary::new(&ws, &[ext.clone()], &brain).unwrap();

    // In-workspace reads auto-allow in all modes
    let inside = b.resolve("src/lib.rs").unwrap();
    assert!(matches!(decide_file_read("view_file", "r", &inside, &b), GateVerdict::AutoAllow));

    // In-workspace writes: gated in Default (Secure), auto-allowed in Turbo
    assert!(matches!(
        decide_file_write("write_to_file", "w", &inside, PermissionMode::Secure, &b),
        GateVerdict::Prompt(GatePromptSpec { reason: GateReason::SecureWrite, allow_prefix_option: false, .. })
    ));
    assert!(matches!(
        decide_file_write("write_to_file", "w", &inside, PermissionMode::Turbo, &b),
        GateVerdict::AutoAllow
    ));

    // Allowed external dir writes follow the same mode contract
    let allowed_ext = b.resolve(ext.join("note.txt").to_str().unwrap()).unwrap();
    assert!(matches!(
        decide_file_write("write_to_file", "w", &allowed_ext, PermissionMode::Secure, &b),
        GateVerdict::Prompt(GatePromptSpec { reason: GateReason::SecureWrite, .. })
    ));
    assert!(matches!(
        decide_file_write("write_to_file", "w", &allowed_ext, PermissionMode::Turbo, &b),
        GateVerdict::AutoAllow
    ));

    // `.git/hooks` write ALWAYS gates (even in Turbo)
    let hook = b.resolve(".git/hooks/pre-commit").unwrap();
    assert!(matches!(
        decide_file_write("write_to_file", "w", &hook, PermissionMode::Turbo, &b),
        GateVerdict::Prompt(GatePromptSpec { reason: GateReason::ProtectedGitInternal, allow_prefix_option: false, .. })
    ));

    // Outside reads and writes ALWAYS gate (even in Turbo)
    let outside = b.resolve(out.join("f.txt").to_str().unwrap()).unwrap();
    assert!(matches!(
        decide_file_read("view_file", "r", &outside, &b),
        GateVerdict::Prompt(GatePromptSpec { reason: GateReason::OutsideBoundary, .. })
    ));
    assert!(matches!(
        decide_file_write("write_to_file", "w", &outside, PermissionMode::Turbo, &b),
        GateVerdict::Prompt(GatePromptSpec { reason: GateReason::OutsideBoundary, .. })
    ));

    // Default and Turbo `run_command` both respect saved prefix whitelist
    let rules = vec!["cargo test".to_string()];
    assert!(matches!(
        decide_run_command("test", "cargo test --lib", b.workspace_root(), PermissionMode::Secure, &rules, &b),
        GateVerdict::AutoAllow
    ));
    assert!(matches!(
        decide_run_command("test", "cargo test --lib", b.workspace_root(), PermissionMode::Turbo, &rules, &b),
        GateVerdict::AutoAllow
    ));
    // Injection / chaining still prompts
    assert!(matches!(
        decide_run_command("test", "cargo test && whoami", b.workspace_root(), PermissionMode::Turbo, &rules, &b),
        GateVerdict::Prompt(GatePromptSpec { allow_prefix_option: false, .. })
    ));
    // Novel terminal command gates in BOTH Default and Turbo
    assert!(matches!(
        decide_run_command("ls", "ls -la", b.workspace_root(), PermissionMode::Turbo, &[], &b),
        GateVerdict::Prompt(GatePromptSpec { reason: GateReason::SecureCommand, allow_prefix_option: true, .. })
    ));
    assert!(matches!(
        decide_run_command("ls", "ls -la", b.workspace_root(), PermissionMode::Secure, &[], &b),
        GateVerdict::Prompt(GatePromptSpec { reason: GateReason::SecureCommand, allow_prefix_option: true, .. })
    ));
    // Hard Safety Floor beats everything
    assert!(matches!(
        decide_run_command("bad", "rm -rf /", b.workspace_root(), PermissionMode::Turbo, &[], &b),
        GateVerdict::HardDeny { .. }
    ));
}

#[test]
fn legacy_request_review_parses_and_deserializes_to_default() {
    assert_eq!(PermissionMode::parse("request_review"), Some(PermissionMode::Secure));
    assert_eq!(PermissionMode::parse("default"), Some(PermissionMode::Secure));
    assert_eq!(PermissionMode::parse("secure"), Some(PermissionMode::Secure));
    assert_eq!(PermissionMode::parse("turbo"), Some(PermissionMode::Turbo));

    let from_json: PermissionMode = serde_json::from_str("\"request_review\"").unwrap();
    assert_eq!(from_json, PermissionMode::Secure);
}
