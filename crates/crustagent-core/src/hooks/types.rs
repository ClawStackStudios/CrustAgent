use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::brain::types::SessionMode;
use crate::security::boundary::{ResolvedPath, WorkspaceBoundary};

/// Lifecycle events at which system and user hooks can fire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HookEvent {
    SessionStart,
    PreInvocation,
    PreToolUse,
    PostToolUse,
    Stop,
}

impl HookEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SessionStart => "SessionStart",
            Self::PreInvocation => "PreInvocation",
            Self::PreToolUse => "PreToolUse",
            Self::PostToolUse => "PostToolUse",
            Self::Stop => "Stop",
        }
    }
}

/// Ownership layer in the monotonic hook cascade (`System -> Global -> Workspace`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookLayer {
    System,
    Global,
    Workspace,
}

/// Monotonic hook decision ordered strictly from least to most restrictive:
/// `Allow < Ask < ForceAsk < Deny`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HookDecision {
    #[default]
    Allow = 0,
    Ask = 1,
    ForceAsk = 2,
    Deny = 3,
}

impl HookDecision {
    /// Returns the more restrictive of `self` and `other` (`deny > force_ask > ask > allow`).
    pub fn tighter(self, other: Self) -> Self {
        self.max(other)
    }

    pub fn is_prompt(self) -> bool {
        matches!(self, Self::Ask | Self::ForceAsk)
    }
}

/// Conditions for a pure-Rust `0ms` declarative `"rule"` hook.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleConditions {
    #[serde(default)]
    pub path_globs: Vec<String>,
    #[serde(default)]
    pub command_regex: Option<String>,
}

/// Pure-Rust declarative hook (`"type": "rule"`), requiring no shell execution.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeclarativeRuleHook {
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub event: HookEvent,
    #[serde(default)]
    pub matcher: Option<String>,
    #[serde(default)]
    pub conditions: RuleConditions,
    #[serde(default)]
    pub action: HookDecision,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Subprocess hook (`"type": "command"`) communicating via JSON on stdin/stdout.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandHook {
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub event: HookEvent,
    #[serde(default)]
    pub matcher: Option<String>,
    pub command: String,
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    #[serde(default)]
    pub fail_action: Option<HookDecision>,
}

/// Tagged union of supported user hook specifications.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HookSpec {
    Rule(DeclarativeRuleHook),
    Command(CommandHook),
}

impl HookSpec {
    pub fn name(&self) -> &str {
        match self {
            Self::Rule(r) => &r.name,
            Self::Command(c) => &c.name,
        }
    }

    pub fn enabled(&self) -> bool {
        match self {
            Self::Rule(r) => r.enabled,
            Self::Command(c) => c.enabled,
        }
    }

    pub fn event(&self) -> HookEvent {
        match self {
            Self::Rule(r) => r.event,
            Self::Command(c) => c.event,
        }
    }

    pub fn matcher(&self) -> Option<&str> {
        match self {
            Self::Rule(r) => r.matcher.as_deref(),
            Self::Command(c) => c.matcher.as_deref(),
        }
    }
}

/// A discovered user hook paired with its cascade layer and source file path.
#[derive(Debug, Clone)]
pub struct LoadedHook {
    pub layer: HookLayer,
    pub source_path: PathBuf,
    pub spec: HookSpec,
}

/// Inputs passed into hook evaluation at a lifecycle or tool boundary.
pub struct HookContext<'a> {
    pub event: HookEvent,
    pub workspace_id: &'a str,
    pub workspace_root: &'a Path,
    pub conversation_id: &'a str,
    pub tool_name: &'a str,
    pub tool_summary: &'a str,
    pub args: &'a Value,
    pub resolved_path: Option<&'a ResolvedPath>,
    pub command: Option<&'a str>,
    pub output: Option<&'a Value>,
    pub session_mode: SessionMode,
    pub plan_locked: bool,
    pub hooks_trusted: bool,
    pub boundary: &'a WorkspaceBoundary,
    pub cancel: &'a CancellationToken,
}

/// Aggregated result from evaluating a hook or the full cascade.
#[derive(Debug, Clone, Default)]
pub struct HookOutcome {
    pub decision: HookDecision,
    pub reason: Option<String>,
    pub gate_label: Option<String>,
    pub overwrite_args: Option<Value>,
    pub ephemeral_messages: Vec<String>,
    pub log_lines: Vec<String>,
}

/// JSON payload returned on `stdout` by a `"type": "command"` hook.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct HookCommandOutput {
    #[serde(default)]
    pub decision: Option<HookDecision>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub overwrite: Option<Value>,
    #[serde(default, alias = "ephemeralMessage")]
    pub ephemeral_message: Option<String>,
    #[serde(default)]
    pub log_line: Option<String>,
}

fn default_true() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monotonic_decision_ordering_holds() {
        assert!(HookDecision::Deny > HookDecision::ForceAsk);
        assert!(HookDecision::ForceAsk > HookDecision::Ask);
        assert!(HookDecision::Ask > HookDecision::Allow);

        assert_eq!(HookDecision::Allow.tighter(HookDecision::Ask), HookDecision::Ask);
        assert_eq!(
            HookDecision::ForceAsk.tighter(HookDecision::Allow),
            HookDecision::ForceAsk
        );
        assert_eq!(HookDecision::Deny.tighter(HookDecision::ForceAsk), HookDecision::Deny);
    }

    #[test]
    fn deserializes_rule_and_command_hooks() {
        let rule_json = r#"{
            "name": "block-private",
            "enabled": true,
            "event": "PreToolUse",
            "matcher": "view_file|write_to_file",
            "type": "rule",
            "conditions": { "path_globs": ["**/.env*"] },
            "action": "deny",
            "reason": "Secrets are off-limits."
        }"#;
        let parsed: HookSpec = serde_json::from_str(rule_json).unwrap();
        assert!(matches!(parsed, HookSpec::Rule(_)));
        assert_eq!(parsed.name(), "block-private");

        let cmd_json = r#"{
            "name": "audit-git",
            "event": "PostToolUse",
            "type": "command",
            "command": "cat >/dev/null"
        }"#;
        let parsed_cmd: HookSpec = serde_json::from_str(cmd_json).unwrap();
        assert!(matches!(parsed_cmd, HookSpec::Command(_)));
        assert!(parsed_cmd.enabled());
    }
}
