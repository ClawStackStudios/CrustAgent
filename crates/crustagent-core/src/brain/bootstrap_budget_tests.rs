use tempfile::TempDir;

use super::bootstrap_budget::*;
use crate::brain::BrainPaths;

#[test]
fn trim_head_tail_utf8_handles_multibyte_emoji_without_panic() {
    let content = format!("HEAD-{}🦀{}TAIL", "🦀".repeat(600), "é".repeat(600));
    let (trimmed, clipped) = trim_head_tail_utf8(&content, 400, "USER.md");
    assert!(clipped);
    assert!(trimmed.starts_with("HEAD-"));
    assert!(trimmed.ends_with("TAIL"));
    assert!(trimmed.contains("truncated middle of USER.md"));
    assert!(trimmed.chars().count() <= 400);
}

#[test]
fn load_global_core_files_reads_subset_without_creating_missing() {
    let tmp = TempDir::new().unwrap();
    let brain_root = tmp.path().join("brain");
    let paths = BrainPaths::from_root(brain_root);
    paths.bootstrap().unwrap();

    assert!(!paths.global_identity_md().exists());
    assert!(!paths.global_soul_md().exists());
    assert!(!paths.global_user_md().exists());
    assert!(!paths.global_tools_md().exists());
    assert!(load_global_core_files(&paths).files.is_empty());

    std::fs::write(paths.global_user_md(), "Name: Lucas\nPrefer: concise answers").unwrap();
    let bundle = load_global_core_files(&paths);
    assert_eq!(bundle.files.len(), 1);
    assert_eq!(bundle.files[0].kind, CoreFileKind::User);
    assert!(!bundle.files[0].truncated);
    assert!(bundle.truncation_signature.is_none());
    assert!(!paths.global_identity_md().exists());
}

#[test]
fn user_md_fixed_4k_cap_sets_truncation_signature() {
    let tmp = TempDir::new().unwrap();
    let paths = BrainPaths::from_root(tmp.path().join("brain"));
    paths.bootstrap().unwrap();
    let big = "a".repeat(USER_MAX_CHARS + 500);
    std::fs::write(paths.global_user_md(), big).unwrap();

    let bundle = load_global_core_files(&paths);
    assert_eq!(bundle.files.len(), 1);
    assert!(bundle.files[0].truncated);
    assert!(bundle.files[0].near_limit);
    assert!(bundle.truncation_signature.is_some());
    assert!(bundle.files[0].content.chars().count() <= USER_MAX_CHARS);
}

#[test]
fn project_story_digest_keeps_tail_and_pointer() {
    let raw = format!(
        "{}\nLAST_DECISION_KEEP",
        "x".repeat(PROJECT_STORY_DIGEST_MAX_CHARS + 400)
    );
    let (digest, clipped) = render_project_story_digest(&raw);
    assert!(clipped);
    assert!(digest.contains("LAST_DECISION_KEEP"));
    assert!(digest.contains("brain_read_story"));
}
