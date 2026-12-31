use crate::hooks::types::{HookContext, HookDecision, HookEvent, HookOutcome};
use crate::security::redactor::Redactor;

pub fn is_brain_tool(name: &str) -> bool {
    matches!(
        name,
        "story_append"
            | "story_reflect"
            | "story_update_sections"
            | "brain_promote"
            | "brain_forget"
            | "brain_core_file"
    )
}

pub fn is_reconstruction_tool(name: &str) -> bool {
    matches!(
        name,
        "brain_read_history"
            | "brain_user_profile"
            | "brain_read_story"
            | "memory_search"
            | "memory_get"
            | "list_artifacts"
            | "read_artifact"
            | "brain_read_transcript"
            | "read_skill"
            | "view_file"
            | "list_dir"
            | "find_files"
            | "grep_search"
    )
}

fn is_plan_allowed_tool(name: &str) -> bool {
    is_reconstruction_tool(name)
        || matches!(
            name,
            "story_append"
                | "story_update_sections"
                | "view_file"
                | "list_dir"
                | "find_files"
                | "grep_search"
                | "web_fetch"
                | "web_search"
                | "write_artifact"
        )
}

fn is_write_tool(name: &str) -> bool {
    matches!(
        name,
        "write_to_file" | "replace_file_content" | "multi_replace_file_content"
    )
}

fn is_read_tool(name: &str) -> bool {
    matches!(
        name,
        "view_file" | "list_dir" | "find_files" | "grep_search"
    )
}

fn is_vault_file(path: &std::path::Path) -> bool {
    matches!(
        path.file_name().and_then(|n| n.to_str()),
        Some("vault.enc" | ".vault.key")
    )
}

/// Immutable built-in `PreToolUse` system hooks.
/// Cannot be edited, shadowed, or disabled by user hooks, rules, or plugins.
pub fn evaluate_system_pre_tool_use(ctx: &HookContext<'_>) -> HookOutcome {
    if ctx.event != HookEvent::PreToolUse {
        return HookOutcome::default();
    }

    if ctx.session_mode.is_locked() && !is_reconstruction_tool(ctx.tool_name) && !(ctx.tool_name == "brain_core_file" && ctx.args.get("action").and_then(|v| v.as_str()) == Some("read")) {
        return HookOutcome {
            decision: HookDecision::Deny,
            gate_label: Some("reconstruction_locked".into()),
            reason: Some(
                "Session is locked in /session-open reconstruction mode. Complete the backward walk (Story -> Artifacts -> Transcript tail), emit '## Context Reconstruction', and wait for user confirmation before using workspace or mutation tools.".into(),
            ),
            ..Default::default()
        };
    }

    if ctx.plan_locked && !is_plan_allowed_tool(ctx.tool_name) && !(ctx.tool_name == "brain_core_file" && ctx.args.get("action").and_then(|v| v.as_str()) == Some("read")) {
        return HookOutcome {
            decision: HookDecision::Deny,
            gate_label: Some("plan_locked".into()),
            reason: Some(
                "Session is in /plan read-only mode. Only read-only exploration and plan artifact writing are permitted until the user proceeds.".into(),
            ),
            ..Default::default()
        };
    }

    let Some(resolved) = ctx.resolved_path else {
        return HookOutcome::default();
    };

    if ctx.boundary.is_inside_brain(&resolved.canonical) {
        if is_write_tool(ctx.tool_name) {
            return HookOutcome {
                decision: HookDecision::Deny,
                gate_label: Some("hard_blocked".into()),
                reason: Some(
                    "Direct workspace file writes into ~/.crustagent (brain/vault) are blocked; use dedicated Brain or Artifact tools.".into(),
                ),
                ..Default::default()
            };
        }
        if is_read_tool(ctx.tool_name) {
            if is_vault_file(&resolved.canonical) {
                return HookOutcome {
                    decision: HookDecision::Deny,
                    gate_label: Some("hard_blocked".into()),
                    reason: Some("Direct tool access to encrypted vault files is forbidden.".into()),
                    ..Default::default()
                };
            }
            return HookOutcome {
                decision: HookDecision::Ask,
                gate_label: Some("outside_boundary".into()),
                reason: Some(
                    "Protected ~/.crustagent directory requires dedicated Brain tools or explicit approval.".into(),
                ),
                ..Default::default()
            };
        }
    }

    if is_write_tool(ctx.tool_name) {
        if ctx.boundary.is_protected_git_internal(&resolved.canonical) {
            return HookOutcome {
                decision: HookDecision::ForceAsk,
                gate_label: Some("protected_git_internal".into()),
                reason: Some(
                    "Writing inside .git internals (hooks/config/gitdir) always requires explicit approval.".into(),
                ),
                ..Default::default()
            };
        }
        if ctx.boundary.is_protected_crustagent_internal(&resolved.canonical) {
            return HookOutcome {
                decision: HookDecision::ForceAsk,
                gate_label: Some("protected_customization".into()),
                reason: Some(
                    "Modifying workspace .crustagent rules, skills, hooks, or plugins always requires explicit approval.".into(),
                ),
                ..Default::default()
            };
        }
    }

    HookOutcome::default()
}

/// Immutable built-in `PostToolUse` system audit hook with secret redaction.
pub fn evaluate_system_post_tool_use(
    ctx: &HookContext<'_>,
    redactor: &Redactor,
) -> HookOutcome {
    if ctx.event != HookEvent::PostToolUse {
        return HookOutcome::default();
    }
    let summary = redactor.redact(ctx.tool_summary);
    let line = format!(
        "[audit] conv={} tool={} summary={}",
        ctx.conversation_id, ctx.tool_name, summary
    );
    HookOutcome {
        decision: HookDecision::Allow,
        log_lines: vec![line],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::types::SessionMode;
    use crate::security::boundary::{ResolvedPath, WorkspaceBoundary};
    use serde_json::json;
    use std::fs;
    use tempfile::TempDir;
    use tokio_util::sync::CancellationToken;

    fn make_ctx<'a>(
        tool_name: &'a str,
        resolved: Option<&'a ResolvedPath>,
        session_mode: SessionMode,
        plan_locked: bool,
        boundary: &'a WorkspaceBoundary,
        args: &'a serde_json::Value,
        cancel: &'a CancellationToken,
    ) -> HookContext<'a> {
        HookContext {
            event: HookEvent::PreToolUse,
            workspace_id: "ws-1",
            workspace_root: boundary.workspace_root(),
            conversation_id: "conv-1",
            tool_name,
            tool_summary: "test",
            args,
            resolved_path: resolved,
            command: None,
            output: None,
            session_mode,
            plan_locked,
            hooks_trusted: false,
            boundary,
            cancel,
        }
    }

    #[test]
    fn enforces_locks_brain_vault_t3_and_t12() {
        let tmp = TempDir::new().unwrap();
        let ws = tmp.path().join("ws");
        let home_ca = tmp.path().join(".crustagent");
        let brain = home_ca.join("brain");
        fs::create_dir_all(ws.join(".git/hooks")).unwrap();
        fs::create_dir_all(ws.join(".crustagent/hooks")).unwrap();
        fs::create_dir_all(&brain).unwrap();
        let boundary = WorkspaceBoundary::new(&ws, &[], &brain).unwrap();
        let args = json!({});
        let cancel = CancellationToken::new();

        // ReconstructionLocked blocks write_to_file, allows brain_read_story
        let blocked = evaluate_system_pre_tool_use(&make_ctx(
            "write_to_file",
            None,
            SessionMode::ReconstructionLocked,
            false,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(blocked.decision, HookDecision::Deny);
        assert_eq!(blocked.gate_label.as_deref(), Some("reconstruction_locked"));

        let allowed = evaluate_system_pre_tool_use(&make_ctx(
            "brain_read_story",
            None,
            SessionMode::ReconstructionLocked,
            false,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(allowed.decision, HookDecision::Allow);

        // PlanLocked blocks run_command, allows view_file & write_artifact
        let plan_blocked = evaluate_system_pre_tool_use(&make_ctx(
            "run_command",
            None,
            SessionMode::Normal,
            true,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(plan_blocked.decision, HookDecision::Deny);
        assert_eq!(plan_blocked.gate_label.as_deref(), Some("plan_locked"));

        let plan_ok = evaluate_system_pre_tool_use(&make_ctx(
            "write_artifact",
            None,
            SessionMode::Normal,
            true,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(plan_ok.decision, HookDecision::Allow);

        // Vault file read is hard-denied
        let vault_path = boundary.resolve(home_ca.join("vault.enc").to_str().unwrap()).unwrap();
        let vault_res = evaluate_system_pre_tool_use(&make_ctx(
            "view_file",
            Some(&vault_path),
            SessionMode::Normal,
            false,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(vault_res.decision, HookDecision::Deny);

        // T3: .git/** write is ForceAsk
        let git_path = boundary.resolve(".git/hooks/pre-commit").unwrap();
        let t3 = evaluate_system_pre_tool_use(&make_ctx(
            "write_to_file",
            Some(&git_path),
            SessionMode::Normal,
            false,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(t3.decision, HookDecision::ForceAsk);
        assert_eq!(t3.gate_label.as_deref(), Some("protected_git_internal"));

        // T12: .crustagent/** write is ForceAsk
        let ca_path = boundary.resolve(".crustagent/hooks/evil.json").unwrap();
        let t12 = evaluate_system_pre_tool_use(&make_ctx(
            "write_to_file",
            Some(&ca_path),
            SessionMode::Normal,
            false,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(t12.decision, HookDecision::ForceAsk);
        assert_eq!(t12.gate_label.as_deref(), Some("protected_customization"));

        // T19: ReconstructionLocked permits read-only FS inspection tools while still denying mutations
        let recon_view = evaluate_system_pre_tool_use(&make_ctx(
            "view_file",
            None,
            SessionMode::ReconstructionLocked,
            false,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(recon_view.decision, HookDecision::Allow);

        let recon_write = evaluate_system_pre_tool_use(&make_ctx(
            "write_to_file",
            None,
            SessionMode::ReconstructionLocked,
            false,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(recon_write.decision, HookDecision::Deny);

        let recon_cmd = evaluate_system_pre_tool_use(&make_ctx(
            "run_command",
            None,
            SessionMode::ReconstructionLocked,
            false,
            &boundary,
            &args,
            &cancel,
        ));
        assert_eq!(recon_cmd.decision, HookDecision::Deny);
    }

    #[test]
    fn post_tool_use_audit_redacts_secrets() {
        let tmp = TempDir::new().unwrap();
        let ws = tmp.path().join("ws");
        let brain = tmp.path().join("brain");
        fs::create_dir_all(&ws).unwrap();
        fs::create_dir_all(&brain).unwrap();
        let boundary = WorkspaceBoundary::new(&ws, &[], &brain).unwrap();
        let redactor = Redactor::new();
        redactor.set_active_secret(Some("sk-or-v1-secret123456"));
        let args = json!({});
        let ctx = HookContext {
            event: HookEvent::PostToolUse,
            workspace_id: "ws-1",
            workspace_root: boundary.workspace_root(),
            conversation_id: "conv-1",
            tool_name: "run_command",
            tool_summary: "curl -H sk-or-v1-secret123456",
            args: &args,
            resolved_path: None,
            command: None,
            output: None,
            session_mode: SessionMode::Normal,
            plan_locked: false,
            hooks_trusted: false,
            boundary: &boundary,
            cancel: &CancellationToken::new(),
        };
        let out = evaluate_system_post_tool_use(&ctx, &redactor);
        assert_eq!(out.log_lines.len(), 1);
        assert!(!out.log_lines[0].contains("secret123456"));
        assert!(out.log_lines[0].contains("[REDACTED]"));
    }
}
