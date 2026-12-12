use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use regex::Regex;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;

use crate::hooks::types::{
    CommandHook, DeclarativeRuleHook, HookCommandOutput, HookContext, HookDecision, HookLayer,
    HookOutcome, HookSpec, LoadedHook,
};

const DEFAULT_HOOK_TIMEOUT_SECS: u64 = 10;
const MAX_HOOK_TIMEOUT_SECS: u64 = 30;
const MAX_HOOK_STDOUT_BYTES: usize = 64 * 1024;

/// Evaluates a single user hook (`Rule` in 0ms pure Rust, or `Command` with T13/T16 hardening).
pub async fn evaluate_user_hook(hook: &LoadedHook, ctx: &HookContext<'_>) -> HookOutcome {
    if !hook.spec.enabled() || hook.spec.event() != ctx.event {
        return HookOutcome::default();
    }
    if !matches_tool_matcher(hook.spec.matcher(), ctx.tool_name) {
        return HookOutcome::default();
    }

    match &hook.spec {
        HookSpec::Rule(rule) => evaluate_rule_hook(rule, ctx),
        HookSpec::Command(cmd) => evaluate_command_hook(hook.layer, cmd, ctx).await,
    }
}

fn matches_tool_matcher(matcher: Option<&str>, tool_name: &str) -> bool {
    let Some(pat) = matcher.map(str::trim).filter(|s| !s.is_empty() && *s != "*") else {
        return true;
    };
    let anchored = format!("^(?:{pat})$");
    Regex::new(&anchored)
        .map(|re| re.is_match(tool_name))
        .unwrap_or_else(|_| pat.split('|').any(|seg| seg.trim() == tool_name))
}

fn evaluate_rule_hook(rule: &DeclarativeRuleHook, ctx: &HookContext<'_>) -> HookOutcome {
    if !rule.conditions.path_globs.is_empty() {
        let candidate_raw = ctx.args.get("path").and_then(|v| v.as_str());
        let candidate_canon = ctx
            .resolved_path
            .map(|r| r.canonical.to_string_lossy().into_owned());
        let matched = rule.conditions.path_globs.iter().any(|glob| {
            let Ok(re) = glob_to_regex(glob) else {
                return false;
            };
            candidate_raw.is_some_and(|p| re.is_match(p))
                || candidate_canon.as_deref().is_some_and(|p| re.is_match(p))
        });
        if !matched {
            return HookOutcome::default();
        }
    }

    if let Some(cmd_re) = rule.conditions.command_regex.as_deref() {
        let Some(cmd) = ctx.command.or_else(|| ctx.args.get("command").and_then(|v| v.as_str())) else {
            return HookOutcome::default();
        };
        let Ok(re) = Regex::new(cmd_re) else {
            return HookOutcome::default();
        };
        if !re.is_match(cmd) {
            return HookOutcome::default();
        }
    }

    HookOutcome {
        decision: rule.action,
        reason: rule.reason.clone(),
        gate_label: Some(format!("hook:{}", rule.name)),
        ..Default::default()
    }
}

fn glob_to_regex(glob: &str) -> Result<Regex, regex::Error> {
    let mut out = String::from("^");
    let chars: Vec<char> = glob.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '*' if chars.get(i + 1) == Some(&'*') => {
                if chars.get(i + 2) == Some(&'/') {
                    out.push_str("(?:.*/)?");
                    i += 3;
                } else {
                    out.push_str(".*");
                    i += 2;
                }
            }
            '*' => {
                out.push_str("[^/]*");
                i += 1;
            }
            '?' => {
                out.push_str("[^/]");
                i += 1;
            }
            c => {
                out.push_str(&regex::escape(&c.to_string()));
                i += 1;
            }
        }
    }
    out.push('$');
    Regex::new(&out)
}

async fn evaluate_command_hook(
    layer: HookLayer,
    hook: &CommandHook,
    ctx: &HookContext<'_>,
) -> HookOutcome {
    let fail_decision = hook.fail_action.unwrap_or(HookDecision::Ask).max(HookDecision::Ask);

    // T13: Workspace command hooks require explicit workspace trust.
    if layer == HookLayer::Workspace && !ctx.hooks_trusted {
        return HookOutcome {
            decision: HookDecision::Ask,
            gate_label: Some(format!("hook_untrusted:{}", hook.name)),
            reason: Some(format!(
                "Workspace command hook '{}' requires explicit workspace hooks trust before execution.",
                hook.name
            )),
            ..Default::default()
        };
    }

    let timeout = Duration::from_secs(
        hook.timeout_secs
            .unwrap_or(DEFAULT_HOOK_TIMEOUT_SECS)
            .clamp(1, MAX_HOOK_TIMEOUT_SECS),
    );
    let payload = json!({
        "event": ctx.event.as_str(),
        "workspace_id": ctx.workspace_id,
        "workspace_root": ctx.workspace_root.display().to_string(),
        "conversation_id": ctx.conversation_id,
        "tool_name": ctx.tool_name,
        "tool_summary": ctx.tool_summary,
        "args": ctx.args,
        "command": ctx.command,
        "output": ctx.output,
    });
    let stdin_bytes = serde_json::to_vec(&payload).unwrap_or_default();

    let mut cmd = build_hook_command(&hook.command, ctx.workspace_root);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return fail_closed(&hook.name, fail_decision, format!("spawn failed: {e}")),
    };
    let pid = child.id();

    // T16: Write payload and immediately close stdin so hooks never hang waiting for EOF.
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(&stdin_bytes).await;
        let _ = stdin.shutdown().await;
        drop(stdin);
    }

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let out_task = tokio::spawn(read_capped(stdout, MAX_HOOK_STDOUT_BYTES + 1));
    let err_task = tokio::spawn(read_capped(stderr, 8192));

    let wait_res = tokio::select! {
        biased;
        _ = ctx.cancel.cancelled() => {
            kill_pgid_before_reap(&mut child, pid).await;
            out_task.abort();
            err_task.abort();
            return fail_closed(&hook.name, fail_decision, "cancelled".into());
        }
        _ = tokio::time::sleep(timeout) => {
            kill_pgid_before_reap(&mut child, pid).await;
            out_task.abort();
            err_task.abort();
            return fail_closed(&hook.name, fail_decision, format!("timed out after {}s", timeout.as_secs()));
        }
        st = child.wait() => st,
    };

    let status = match wait_res {
        Ok(s) => s,
        Err(e) => return fail_closed(&hook.name, fail_decision, format!("wait error: {e}")),
    };
    let stdout_bytes = out_task.await.unwrap_or_default();
    let _ = err_task.await;

    if !status.success() {
        return fail_closed(
            &hook.name,
            fail_decision,
            format!("exited with status {:?}", status.code()),
        );
    }
    if stdout_bytes.len() > MAX_HOOK_STDOUT_BYTES {
        return fail_closed(&hook.name, fail_decision, "stdout exceeded 64 KiB cap".into());
    }
    let trimmed = String::from_utf8_lossy(&stdout_bytes).trim().to_string();
    if trimmed.is_empty() {
        return HookOutcome::default();
    }
    let parsed: HookCommandOutput = match serde_json::from_str(&trimmed) {
        Ok(p) => p,
        Err(e) => return fail_closed(&hook.name, fail_decision, format!("invalid JSON output: {e}")),
    };

    HookOutcome {
        decision: parsed.decision.unwrap_or(HookDecision::Allow),
        reason: parsed.reason,
        gate_label: Some(format!("hook:{}", hook.name)),
        overwrite_args: parsed.overwrite,
        ephemeral_messages: parsed.ephemeral_message.into_iter().collect(),
        log_lines: parsed.log_line.into_iter().collect(),
    }
}

fn fail_closed(name: &str, decision: HookDecision, detail: String) -> HookOutcome {
    HookOutcome {
        decision,
        gate_label: Some(format!("hook_error:{name}")),
        reason: Some(format!("Hook '{name}' failed closed ({detail}).")),
        ..Default::default()
    }
}

fn build_hook_command(command: &str, cwd: &Path) -> Command {
    #[cfg(unix)]
    let mut cmd = {
        let mut c = Command::new("sh");
        c.arg("-c").arg(command);
        c
    };
    #[cfg(windows)]
    let mut cmd = {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(command);
        c
    };
    cmd.current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .env("CI", "true");
    for (k, _) in std::env::vars() {
        let upper = k.to_ascii_uppercase();
        if upper == "OPENROUTER_API_KEY" || upper.starts_with("CRUSTAGENT_") {
            cmd.env_remove(&k);
        }
    }
    #[cfg(unix)]
    unsafe {
        cmd.pre_exec(|| {
            if libc::setpgid(0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    cmd
}

async fn read_capped<R: tokio::io::AsyncRead + Unpin>(mut reader: Option<R>, cap: usize) -> Vec<u8> {
    let Some(ref mut r) = reader else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut buf = [0u8; 4096];
    while let Ok(n) = r.read(&mut buf).await {
        if n == 0 {
            break;
        }
        let take = n.min(cap.saturating_sub(out.len()));
        out.extend_from_slice(&buf[..take]);
        if out.len() >= cap {
            break;
        }
    }
    out
}

async fn kill_pgid_before_reap(child: &mut tokio::process::Child, pid: Option<u32>) {
    #[cfg(unix)]
    if let Some(p) = pid {
        let pgid = -(p as libc::pid_t);
        unsafe {
            libc::kill(pgid, libc::SIGTERM);
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
        unsafe {
            libc::kill(pgid, libc::SIGKILL);
        }
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        let _ = child.start_kill();
    }
    let _ = tokio::time::timeout(Duration::from_secs(2), child.wait()).await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::types::SessionMode;
    use crate::hooks::types::{HookEvent, RuleConditions};
    use crate::security::boundary::WorkspaceBoundary;
    use std::fs;
    use std::path::PathBuf;
    use tempfile::TempDir;
    use tokio_util::sync::CancellationToken;

    #[tokio::test]
    async fn evaluates_rule_hooks_for_globs_and_command_regex() {
        let tmp = TempDir::new().unwrap();
        let ws = tmp.path().join("ws");
        let brain = tmp.path().join("brain");
        fs::create_dir_all(&ws).unwrap();
        fs::create_dir_all(&brain).unwrap();
        let boundary = WorkspaceBoundary::new(&ws, &[], &brain).unwrap();

        let env_hook = LoadedHook {
            layer: HookLayer::Global,
            source_path: PathBuf::from("block-env.json"),
            spec: HookSpec::Rule(DeclarativeRuleHook {
                name: "block-env".into(),
                enabled: true,
                event: HookEvent::PreToolUse,
                matcher: Some("view_file|write_to_file".into()),
                conditions: RuleConditions {
                    path_globs: vec!["**/.env*".into()],
                    command_regex: None,
                },
                action: HookDecision::Deny,
                reason: Some("env files blocked".into()),
            }),
        };

        let args = json!({ "path": "config/.env.production" });
        let ctx = HookContext {
            event: HookEvent::PreToolUse,
            workspace_id: "ws-1",
            workspace_root: boundary.workspace_root(),
            conversation_id: "conv-1",
            tool_name: "view_file",
            tool_summary: "read env",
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
        let res = evaluate_user_hook(&env_hook, &ctx).await;
        assert_eq!(res.decision, HookDecision::Deny);
    }

    #[tokio::test]
    async fn command_hook_enforces_t13_trust_and_t16_timeout_fail_closed() {
        let tmp = TempDir::new().unwrap();
        let ws = tmp.path().join("ws");
        let brain = tmp.path().join("brain");
        fs::create_dir_all(&ws).unwrap();
        fs::create_dir_all(&brain).unwrap();
        let boundary = WorkspaceBoundary::new(&ws, &[], &brain).unwrap();
        let args = json!({ "path": "a.txt" });

        let ws_cmd = LoadedHook {
            layer: HookLayer::Workspace,
            source_path: PathBuf::from("ws-cmd.json"),
            spec: HookSpec::Command(CommandHook {
                name: "ws-cmd".into(),
                enabled: true,
                event: HookEvent::PreToolUse,
                matcher: None,
                command: r#"cat >/dev/null; echo '{"decision":"deny","reason":"blocked by script"}'"#.into(),
                timeout_secs: Some(5),
                fail_action: None,
            }),
        };

        // T13: untrusted workspace command hook does not execute, returns Ask
        let untrusted_ctx = HookContext {
            event: HookEvent::PreToolUse,
            workspace_id: "ws-1",
            workspace_root: boundary.workspace_root(),
            conversation_id: "conv-1",
            tool_name: "view_file",
            tool_summary: "read",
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
        let r_untrusted = evaluate_user_hook(&ws_cmd, &untrusted_ctx).await;
        assert_eq!(r_untrusted.decision, HookDecision::Ask);

        // Trusted workspace command hook executes, closes stdin, and returns Deny
        let trusted_ctx = HookContext {
            hooks_trusted: true,
            ..untrusted_ctx
        };
        let r_trusted = evaluate_user_hook(&ws_cmd, &trusted_ctx).await;
        assert_eq!(r_trusted.decision, HookDecision::Deny);
        assert_eq!(r_trusted.reason.as_deref(), Some("blocked by script"));

        // T16: Timeout kills process group and fails closed (Ask)
        let slow_cmd = LoadedHook {
            layer: HookLayer::Global,
            source_path: PathBuf::from("slow.json"),
            spec: HookSpec::Command(CommandHook {
                name: "slow".into(),
                enabled: true,
                event: HookEvent::PreToolUse,
                matcher: None,
                command: "sleep 15".into(),
                timeout_secs: Some(1),
                fail_action: Some(HookDecision::Deny),
            }),
        };
        let r_slow = evaluate_user_hook(&slow_cmd, &trusted_ctx).await;
        assert_eq!(r_slow.decision, HookDecision::Deny);
    }
}
