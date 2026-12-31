use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::brain::types::PermissionMode;
use crate::gate::prefix::{matches_prefix_rules, sanitize_display, suggest_prefix};
use crate::gate::safety_floor::{evaluate_command, SafetyFloorVerdict};
use crate::security::boundary::{BoundaryClass, ResolvedPath, WorkspaceBoundary};
use crate::security::web_policy::{
    evaluate_web_rules, ParsedWebTarget, WebPermissionRuleRecord, WebRuleMatch,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateReason {
    SecureCommand,
    SecureWrite,
    OutsideBoundary,
    SafetyFloor,
    ProtectedGitInternal,
    ProtectedCustomization,
    WebFetch,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatePromptSpec {
    pub tool_name: String,
    pub tool_summary: String,
    pub reason: GateReason,
    pub reason_detail: String,
    pub target_display: String,
    pub allow_prefix_option: bool,
    pub suggested_prefix: Option<String>,
    pub allow_site_options: bool,
    pub suggested_site: Option<String>,
}

#[derive(Debug, Clone)]
pub enum GateVerdict {
    AutoAllow,
    HardDeny { reason: String },
    Prompt(GatePromptSpec),
}

pub fn decide_web_fetch(
    tool_name: &str,
    tool_summary: &str,
    target: &ParsedWebTarget,
    rules: &[WebPermissionRuleRecord],
) -> GateVerdict {
    match evaluate_web_rules(target, rules) {
        WebRuleMatch::Denied { pattern } => GateVerdict::HardDeny {
            reason: format!("Blocked by web deny rule '{pattern}'"),
        },
        WebRuleMatch::Allowed { .. } => GateVerdict::AutoAllow,
        WebRuleMatch::Unmatched => GateVerdict::Prompt(GatePromptSpec {
            tool_name: tool_name.to_string(),
            tool_summary: tool_summary.to_string(),
            reason: GateReason::WebFetch,
            reason_detail: format!(
                "Outbound HTTPS request to '{}' is not in Allowed Sites and requires approval",
                target.host
            ),
            target_display: sanitize_display(&target.normalized_url),
            allow_prefix_option: false,
            suggested_prefix: None,
            allow_site_options: true,
            suggested_site: Some(target.host.clone()),
        }),
    }
}

pub fn decide_file_read(
    tool_name: &str,
    tool_summary: &str,
    resolved: &ResolvedPath,
    boundary: &WorkspaceBoundary,
) -> GateVerdict {
    if boundary.is_inside_brain(&resolved.canonical) {
        return GateVerdict::Prompt(GatePromptSpec {
            tool_name: tool_name.to_string(),
            tool_summary: tool_summary.to_string(),
            reason: GateReason::OutsideBoundary,
            reason_detail: "Protected ~/.crustagent directory requires dedicated Brain tools or explicit approval".into(),
            target_display: sanitize_display(&resolved.canonical.display().to_string()),
            allow_prefix_option: false,
            suggested_prefix: None,
            allow_site_options: false,
            suggested_site: None,
        });
    }
    match resolved.class {
        BoundaryClass::InsideWorkspace | BoundaryClass::InsideAllowedExternal { .. } => {
            GateVerdict::AutoAllow
        }
        BoundaryClass::OutsideBoundary => GateVerdict::Prompt(GatePromptSpec {
            tool_name: tool_name.to_string(),
            tool_summary: tool_summary.to_string(),
            reason: GateReason::OutsideBoundary,
            reason_detail: "Path is outside the active workspace and allowed external directories"
                .into(),
            target_display: sanitize_display(&resolved.canonical.display().to_string()),
            allow_prefix_option: false,
            suggested_prefix: None,
            allow_site_options: false,
            suggested_site: None,
        }),
    }
}

pub fn decide_file_write(
    tool_name: &str,
    tool_summary: &str,
    resolved: &ResolvedPath,
    mode: PermissionMode,
    boundary: &WorkspaceBoundary,
) -> GateVerdict {
    if boundary.is_inside_brain(&resolved.canonical) {
        return GateVerdict::HardDeny {
            reason: "Direct workspace file writes into ~/.crustagent are blocked; use dedicated Brain or Artifact tools".into(),
        };
    }
    // Trap T3: prevent write-to-RCE via `.git/hooks/*` or `.git/config` even in Secure/Turbo mode
    if boundary.is_protected_git_internal(&resolved.canonical) {
        return GateVerdict::Prompt(GatePromptSpec {
            tool_name: tool_name.to_string(),
            tool_summary: tool_summary.to_string(),
            reason: GateReason::ProtectedGitInternal,
            reason_detail: "Writing inside .git internals (hooks/config/gitdir) always requires explicit approval".into(),
            target_display: sanitize_display(&resolved.canonical.display().to_string()),
            allow_prefix_option: false,
            suggested_prefix: None,
            allow_site_options: false,
            suggested_site: None,
        });
    }
    // Trap T12: prevent silent rule/skill/plugin tampering inside `<workspace>/.crustagent/**`
    if boundary.is_protected_crustagent_internal(&resolved.canonical) {
        return GateVerdict::Prompt(GatePromptSpec {
            tool_name: tool_name.to_string(),
            tool_summary: tool_summary.to_string(),
            reason: GateReason::ProtectedCustomization,
            reason_detail: "Modifying workspace .crustagent rules, skills, or plugins always requires explicit approval".into(),
            target_display: sanitize_display(&resolved.canonical.display().to_string()),
            allow_prefix_option: false,
            suggested_prefix: None,
            allow_site_options: false,
            suggested_site: None,
        });
    }
    match resolved.class {
        BoundaryClass::InsideWorkspace | BoundaryClass::InsideAllowedExternal { .. } => {
            match mode {
                PermissionMode::Turbo => GateVerdict::AutoAllow,
                PermissionMode::Secure => GateVerdict::Prompt(GatePromptSpec {
                    tool_name: tool_name.to_string(),
                    tool_summary: tool_summary.to_string(),
                    reason: GateReason::SecureWrite,
                    reason_detail: "Default mode requires approval before editing workspace files"
                        .into(),
                    target_display: sanitize_display(&resolved.canonical.display().to_string()),
                    allow_prefix_option: false,
                    suggested_prefix: None,
                    allow_site_options: false,
                    suggested_site: None,
                }),
            }
        }
        BoundaryClass::OutsideBoundary => GateVerdict::Prompt(GatePromptSpec {
            tool_name: tool_name.to_string(),
            tool_summary: tool_summary.to_string(),
            reason: GateReason::OutsideBoundary,
            reason_detail: "Write target is outside the active workspace and allowed external directories".into(),
            target_display: sanitize_display(&resolved.canonical.display().to_string()),
            allow_prefix_option: false,
            suggested_prefix: None,
            allow_site_options: false,
            suggested_site: None,
        }),
    }
}

pub fn decide_run_command(
    tool_summary: &str,
    command: &str,
    cwd: &Path,
    mode: PermissionMode,
    saved_prefixes: &[String],
    boundary: &WorkspaceBoundary,
) -> GateVerdict {
    // Stage 1: Hard Safety Floor ALWAYS runs first (even in Turbo mode)
    match evaluate_command(command, cwd, boundary) {
        SafetyFloorVerdict::HardBlock { reason } => return GateVerdict::HardDeny { reason },
        SafetyFloorVerdict::ForceGate { reason } => {
            return GateVerdict::Prompt(GatePromptSpec {
                tool_name: "run_command".to_string(),
                tool_summary: tool_summary.to_string(),
                reason: GateReason::SafetyFloor,
                reason_detail: reason,
                target_display: sanitize_display(command),
                allow_prefix_option: false,
                suggested_prefix: None,
                allow_site_options: false,
                suggested_site: None,
            });
        }
        SafetyFloorVerdict::Clean => {}
    }

    // Stage 2: Whitelist Prefix Matching (enforced in both Default and Turbo modes)
    if matches_prefix_rules(command, saved_prefixes) {
        return GateVerdict::AutoAllow;
    }
    let suggested = suggest_prefix(command);
    let reason_detail = match mode {
        PermissionMode::Turbo => {
            "Turbo mode still requires approval for terminal commands not in your whitelist"
        }
        PermissionMode::Secure => {
            "Default mode requires approval before executing novel terminal commands"
        }
    };
    GateVerdict::Prompt(GatePromptSpec {
        tool_name: "run_command".to_string(),
        tool_summary: tool_summary.to_string(),
        reason: GateReason::SecureCommand,
        reason_detail: reason_detail.into(),
        target_display: sanitize_display(command),
        allow_prefix_option: suggested.is_some(),
        suggested_prefix: suggested,
        allow_site_options: false,
        suggested_site: None,
    })
}

#[cfg(test)]
#[path = "policy_tests.rs"]
mod tests;
