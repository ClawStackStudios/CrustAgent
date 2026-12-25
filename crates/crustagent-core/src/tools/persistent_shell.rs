use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex as AsyncMutex;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::security::redactor::Redactor;

const DEFAULT_TIMEOUT_SECS: u64 = 120;
const MAX_TIMEOUT_SECS: u64 = 600;
const MAX_SHELLS_PER_CONV: usize = 4;
const MAX_OUTPUT_BYTES: usize = 64 * 1024;
const SENTINEL_PREFIX: &str = "__CRUSTAGENT_DONE_";

struct ShellSession {
    conversation_id: String,
    pid: Option<u32>,
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

/// Manages conversation-scoped persistent shell sessions that preserve `cwd` and env vars
/// across sequential `run_command` calls. Hosted inside `ActiveTerminalRegistry`.
#[derive(Clone, Default)]
pub struct PersistentShellRegistry {
    sessions: Arc<StdMutex<HashMap<String, Arc<AsyncMutex<ShellSession>>>>>,
}

impl PersistentShellRegistry {
    /// Execute `command` inside an existing or newly spawned persistent shell for `conv_id`.
    /// On timeout or cancellation, the shell's process group is killed and removed cleanly.
    #[allow(clippy::too_many_arguments)]
    pub async fn run_in_session<F>(
        &self,
        conv_id: &str,
        requested_id: Option<&str>,
        command: &str,
        canonical_cwd: &Path,
        timeout_secs: Option<u64>,
        cancel: CancellationToken,
        redactor: &Redactor,
        extra_env: &[(String, String)],
        on_chunk: F,
    ) -> CoreResult<Value>
    where
        F: Fn(&str) + Send + Sync + 'static,
    {
        if !canonical_cwd.is_dir() {
            return Err(CoreError::Validation(format!(
                "command cwd '{}' is not an existing directory",
                canonical_cwd.display()
            )));
        }

        let (terminal_id, session) =
            self.get_or_spawn(conv_id, requested_id, canonical_cwd)?;
        let timeout = Duration::from_secs(
            timeout_secs
                .unwrap_or(DEFAULT_TIMEOUT_SECS)
                .clamp(1, MAX_TIMEOUT_SECS),
        );

        let mut guard = session.lock().await;
        if guard.conversation_id != conv_id {
            return Err(CoreError::NotFound(format!(
                "persistent terminal '{terminal_id}'"
            )));
        }

        let marker = format!("{SENTINEL_PREFIX}{}__:", Uuid::new_v4().simple());
        let env_prefix = crate::tools::git_attribution::wrap_persistent_env_prefix(extra_env);
        let env_unset = if extra_env.is_empty() {
            String::new()
        } else {
            let keys: Vec<&str> = extra_env.iter().map(|(k, _)| k.as_str()).collect();
            format!("unset {}\n", keys.join(" "))
        };
        let wrapped = format!(
            "{env_prefix}{{ {command}\n}} 2>&1\n__ca_ec=$?\n{env_unset}printf '\\n{marker}%d\\n' \"$__ca_ec\"\n"
        );
        if let Err(e) = guard.stdin.write_all(wrapped.as_bytes()).await {
            drop(guard);
            self.kill_and_remove(&terminal_id).await;
            return Err(CoreError::Io(format!("persistent shell write failed: {e}")));
        }
        if let Err(e) = guard.stdin.flush().await {
            drop(guard);
            self.kill_and_remove(&terminal_id).await;
            return Err(CoreError::Io(format!("persistent shell flush failed: {e}")));
        }

        let deadline = tokio::time::sleep(timeout);
        tokio::pin!(deadline);

        let mut raw_out = String::new();
        let mut truncated = false;
        let mut exit_code: Option<i32> = None;
        let mut timed_out = false;
        let mut cancelled = false;
        let mut line_buf = String::new();

        loop {
            line_buf.clear();
            tokio::select! {
                biased;
                _ = cancel.cancelled() => {
                    cancelled = true;
                    break;
                }
                _ = &mut deadline => {
                    timed_out = true;
                    break;
                }
                read_res = guard.stdout.read_line(&mut line_buf) => {
                    match read_res {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            if let Some(code_str) = line_buf.strip_prefix(&marker) {
                                exit_code = code_str.trim().parse::<i32>().ok();
                                break;
                            }
                            let preview = redactor.redact(&line_buf);
                            on_chunk(&preview);
                            if raw_out.len() + line_buf.len() <= MAX_OUTPUT_BYTES {
                                raw_out.push_str(&line_buf);
                            } else {
                                truncated = true;
                            }
                        }
                    }
                }
            }
        }

        drop(guard);
        if timed_out || cancelled || exit_code.is_none() {
            self.kill_and_remove(&terminal_id).await;
        }

        let output = redactor.redact(raw_out.trim_end_matches('\n'));
        Ok(json!({
            "terminal_id": terminal_id,
            "command_id": terminal_id,
            "persistent": true,
            "exit_code": exit_code,
            "timed_out": timed_out,
            "cancelled": cancelled,
            "truncated": truncated,
            "output": output
        }))
    }

    pub fn kill_all(&self) {
        let sessions: Vec<Arc<AsyncMutex<ShellSession>>> = {
            let mut map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
            map.drain().map(|(_, v)| v).collect()
        };
        for s in sessions {
            if let Ok(mut guard) = s.try_lock() {
                signal_kill_pgid(guard.pid);
                let _ = guard.child.start_kill();
            }
        }
    }

    async fn kill_and_remove(&self, terminal_id: &str) {
        let entry = {
            let mut map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
            map.remove(terminal_id)
        };
        let Some(session) = entry else { return };
        let mut guard = session.lock().await;
        signal_kill_pgid(guard.pid);
        let _ = guard.child.start_kill();
        let _ = tokio::time::timeout(Duration::from_secs(2), guard.child.wait()).await;
    }

    fn get_or_spawn(
        &self,
        conv_id: &str,
        requested_id: Option<&str>,
        canonical_cwd: &Path,
    ) -> CoreResult<(String, Arc<AsyncMutex<ShellSession>>)> {
        let id = requested_id
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| format!("sh-{}", Uuid::new_v4().simple()));

        let mut map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(existing) = map.get(&id) {
            return Ok((id, existing.clone()));
        }

        let conv_count = map
            .values()
            .filter(|s| {
                s.try_lock()
                    .map(|g| g.conversation_id == conv_id)
                    .unwrap_or(false)
            })
            .count();
        if conv_count >= MAX_SHELLS_PER_CONV {
            return Err(CoreError::Validation(format!(
                "conversation already has {MAX_SHELLS_PER_CONV} persistent shells"
            )));
        }

        let session = spawn_shell(conv_id, canonical_cwd)?;
        let arc = Arc::new(AsyncMutex::new(session));
        map.insert(id.clone(), arc.clone());
        Ok((id, arc))
    }
}

fn spawn_shell(conv_id: &str, cwd: &Path) -> CoreResult<ShellSession> {
    #[cfg(unix)]
    let mut cmd = Command::new("sh");
    #[cfg(windows)]
    let mut cmd = Command::new("cmd");

    cmd.current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .env("GIT_TERMINAL_PROMPT", "0")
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

    let mut child = cmd.spawn()?;
    let pid = child.id();
    let stdin = child
        .stdin
        .take()
        .ok_or_else(|| CoreError::Internal("failed to open persistent shell stdin".into()))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| CoreError::Internal("failed to open persistent shell stdout".into()))?;

    Ok(ShellSession {
        conversation_id: conv_id.to_string(),
        pid,
        child,
        stdin,
        stdout: BufReader::new(stdout),
    })
}

fn signal_kill_pgid(pid: Option<u32>) {
    #[cfg(unix)]
    if let Some(p) = pid {
        unsafe {
            libc::kill(-(p as libc::pid_t), libc::SIGKILL);
        }
    }
    #[cfg(not(unix))]
    let _ = pid;
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn preserves_env_and_cwd_and_isolates_conversations() {
        let tmp = TempDir::new().unwrap();
        let sub = tmp.path().join("nested");
        std::fs::create_dir_all(&sub).unwrap();
        let reg = PersistentShellRegistry::default();
        let redactor = Redactor::new();

        let r1 = reg
            .run_in_session("conv-a", None, "export FOO=hello && cd nested", tmp.path(), Some(10), CancellationToken::new(), &redactor, &[], |_| {})
            .await
            .unwrap();
        let tid = r1["terminal_id"].as_str().unwrap().to_string();
        assert_eq!(r1["exit_code"], 0);

        let r2 = reg
            .run_in_session("conv-a", Some(&tid), "echo $FOO:$(basename \"$PWD\")", tmp.path(), Some(10), CancellationToken::new(), &redactor, &[], |_| {})
            .await
            .unwrap();
        assert_eq!(r2["output"].as_str().unwrap().trim(), "hello:nested");

        // Cross-conversation access rejected as NotFound
        let err = reg
            .run_in_session("conv-b", Some(&tid), "echo nope", tmp.path(), Some(10), CancellationToken::new(), &redactor, &[], |_| {})
            .await;
        assert!(matches!(err, Err(CoreError::NotFound(_))));
        reg.kill_all();
    }
}
