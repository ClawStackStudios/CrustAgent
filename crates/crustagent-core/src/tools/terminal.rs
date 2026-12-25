use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::security::redactor::Redactor;

const DEFAULT_TIMEOUT_SECS: u64 = 120;
const MAX_TIMEOUT_SECS: u64 = 600;
const HEAD_CAP_BYTES: usize = 16 * 1024;
const TAIL_CAP_BYTES: usize = 48 * 1024;
const TOTAL_CAP_BYTES: usize = HEAD_CAP_BYTES + TAIL_CAP_BYTES;

#[derive(Clone, Default)]
pub struct ActiveTerminalRegistry {
    handles: Arc<Mutex<HashMap<String, CancellationToken>>>,
    tasks: crate::tools::task_registry::TaskRegistry,
    shells: crate::tools::persistent_shell::PersistentShellRegistry,
    ptys: crate::tools::pty_session::PtyRegistry,
}

impl ActiveTerminalRegistry {
    pub fn tasks(&self) -> &crate::tools::task_registry::TaskRegistry {
        &self.tasks
    }

    pub fn shells(&self) -> &crate::tools::persistent_shell::PersistentShellRegistry {
        &self.shells
    }

    pub fn ptys(&self) -> &crate::tools::pty_session::PtyRegistry {
        &self.ptys
    }

    pub fn register(&self, command_id: String, cancel: CancellationToken) {
        let mut map = self
            .handles
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.insert(command_id, cancel);
    }

    pub fn unregister(&self, command_id: &str) {
        if let Ok(mut map) = self.handles.lock() {
            map.remove(command_id);
        }
    }

    /// Kill a session-owned running command by its `command_id` (never arbitrary OS PIDs).
    pub fn kill(&self, command_id: &str) -> CoreResult<bool> {
        let token = {
            let map = self
                .handles
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            map.get(command_id).cloned()
        };
        if let Some(tok) = token {
            tok.cancel();
            return Ok(true);
        }
        self.tasks.kill_any_ui(command_id)
    }

    /// Cancel all running terminal commands during application shutdown.
    pub fn kill_all(&self) {
        let tokens: Vec<CancellationToken> = {
            let map = self
                .handles
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            map.values().cloned().collect()
        };
        for tok in tokens {
            tok.cancel();
        }
        self.tasks.kill_all();
        self.shells.kill_all();
        self.ptys.kill_all();
    }

    /// Number of running terminal commands still awaiting process-group reap.
    pub fn active_count(&self) -> usize {
        self.handles
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len()
    }
}

struct RegistryGuard {
    reg: ActiveTerminalRegistry,
    id: String,
}

impl Drop for RegistryGuard {
    fn drop(&mut self) {
        self.reg.unregister(&self.id);
    }
}

/// Execute a shell command inside canonical `cwd` with:
/// - dedicated Unix process group (`setpgid(0, 0)`) so `-pgid` kills grandchildren cleanly
/// - scrubbed child environment (strips `OPENROUTER_API_KEY` & `CRUSTAGENT_*`)
/// - concurrent stdout+stderr pipe readers (zero 64 KiB pipe deadlock)
/// - 64 KiB head+tail truncation (16 KiB head + 48 KiB tail)
/// - central secret redaction across assembled output
pub async fn exec_run_command<F>(
    command: &str,
    canonical_cwd: &Path,
    timeout_secs: Option<u64>,
    parent_cancel: CancellationToken,
    registry: &ActiveTerminalRegistry,
    redactor: &Redactor,
    on_chunk: F,
) -> CoreResult<Value>
where
    F: Fn(&str) + Send + Sync + 'static,
{
    exec_run_command_with_id(
        Uuid::new_v4().to_string(),
        command,
        canonical_cwd,
        timeout_secs,
        parent_cancel,
        registry,
        redactor,
        on_chunk,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn exec_run_command_with_id<F>(
    command_id: String,
    command: &str,
    canonical_cwd: &Path,
    timeout_secs: Option<u64>,
    parent_cancel: CancellationToken,
    registry: &ActiveTerminalRegistry,
    redactor: &Redactor,
    on_chunk: F,
) -> CoreResult<Value>
where
    F: Fn(&str) + Send + Sync + 'static,
{
    exec_run_command_with_id_env(
        command_id,
        command,
        canonical_cwd,
        timeout_secs,
        parent_cancel,
        registry,
        redactor,
        &[],
        on_chunk,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn exec_run_command_with_id_env<F>(
    command_id: String,
    command: &str,
    canonical_cwd: &Path,
    timeout_secs: Option<u64>,
    parent_cancel: CancellationToken,
    registry: &ActiveTerminalRegistry,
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

    let timeout = Duration::from_secs(
        timeout_secs
            .unwrap_or(DEFAULT_TIMEOUT_SECS)
            .clamp(1, MAX_TIMEOUT_SECS),
    );
    let cmd_cancel = parent_cancel.child_token();
    registry.register(command_id.clone(), cmd_cancel.clone());
    let _reg_guard = RegistryGuard {
        reg: registry.clone(),
        id: command_id.clone(),
    };

    let mut cmd = build_shell_command(command, canonical_cwd, extra_env);
    let mut child = cmd.spawn()?;
    let pid = child.id();

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(64);

    let out_task = tokio::spawn(drain_pipe(stdout, tx.clone()));
    let err_task = tokio::spawn(drain_pipe(stderr, tx));

    let mut captured: Vec<u8> = Vec::new();
    let mut timed_out = false;
    let mut cancelled = false;
    let mut exit_code: Option<i32> = None;

    let deadline = tokio::time::sleep(timeout);
    tokio::pin!(deadline);

    let on_chunk = Arc::new(on_chunk);

    loop {
        tokio::select! {
            biased;
            _ = cmd_cancel.cancelled() => {
                cancelled = true;
                kill_process_group_before_reap(&mut child, pid).await;
                break;
            }
            _ = &mut deadline => {
                timed_out = true;
                kill_process_group_before_reap(&mut child, pid).await;
                break;
            }
            chunk = rx.recv() => {
                match chunk {
                    Some(bytes) => {
                        let preview = redactor.redact(&String::from_utf8_lossy(&bytes));
                        on_chunk(&preview);
                        captured.extend_from_slice(&bytes);
                    }
                    None => {
                        // Pipes closed; wait for process exit
                        if let Ok(status) = child.wait().await {
                            exit_code = status.code();
                        }
                        break;
                    }
                }
            }
            status = child.wait() => {
                if let Ok(st) = status {
                    exit_code = st.code();
                }
                // Drain remaining buffered pipe bytes for up to 200ms
                let drain_deadline = tokio::time::sleep(Duration::from_millis(200));
                tokio::pin!(drain_deadline);
                loop {
                    tokio::select! {
                        _ = &mut drain_deadline => break,
                        chunk = rx.recv() => match chunk {
                            Some(bytes) => captured.extend_from_slice(&bytes),
                            None => break,
                        }
                    }
                }
                break;
            }
        }
    }

    out_task.abort();
    err_task.abort();

    let (truncated_text, was_truncated) = truncate_head_tail_utf8(&captured);
    let redacted = redactor.redact(&truncated_text);

    Ok(json!({
        "command_id": command_id,
        "exit_code": exit_code,
        "timed_out": timed_out,
        "cancelled": cancelled,
        "truncated": was_truncated,
        "output": redacted
    }))
}

fn build_shell_command(command: &str, cwd: &Path, extra_env: &[(String, String)]) -> Command {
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
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("CI", "true");

    // Scrub sensitive env vars case-insensitively so child processes cannot dump secrets
    for (k, _) in std::env::vars() {
        let upper = k.to_ascii_uppercase();
        if upper == "OPENROUTER_API_KEY" || upper.starts_with("CRUSTAGENT_") {
            cmd.env_remove(&k);
        }
    }

    // Apply scoped per-command overrides (e.g. git attribution GIT_CONFIG_*)
    for (k, v) in extra_env {
        cmd.env(k, v);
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

async fn drain_pipe<R: tokio::io::AsyncRead + Unpin>(
    mut reader: Option<R>,
    tx: mpsc::Sender<Vec<u8>>,
) {
    let Some(ref mut r) = reader else {
        return;
    };
    let mut buf = [0u8; 4096];
    while let Ok(n) = r.read(&mut buf).await {
        if n == 0 {
            break;
        }
        if tx.send(buf[..n].to_vec()).await.is_err() {
            break;
        }
    }
}

/// Kill the entire process group (`-pgid`) BEFORE calling `child.wait()` to prevent PID reuse.
async fn kill_process_group_before_reap(child: &mut tokio::process::Child, pid: Option<u32>) {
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

fn truncate_head_tail_utf8(bytes: &[u8]) -> (String, bool) {
    if bytes.len() <= TOTAL_CAP_BYTES {
        return (String::from_utf8_lossy(bytes).into_owned(), false);
    }
    let head = String::from_utf8_lossy(&bytes[..HEAD_CAP_BYTES]);
    let tail_start = bytes.len() - TAIL_CAP_BYTES;
    let tail = String::from_utf8_lossy(&bytes[tail_start..]);
    let omitted = bytes.len() - TOTAL_CAP_BYTES;
    (
        format!("{head}\n\n... [{omitted} bytes omitted] ...\n\n{tail}"),
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn scrubs_openrouter_env_redacts_output_and_kills_on_cancel() {
        let tmp = TempDir::new().unwrap();
        let reg = ActiveTerminalRegistry::default();
        let redactor = Redactor::new();
        redactor.set_active_secret(Some("sk-or-v1-leakedterminalkey1234"));

        let res = exec_run_command(
            "echo sk-or-v1-leakedterminalkey1234 && echo done",
            tmp.path(),
            Some(10),
            CancellationToken::new(),
            &reg,
            &redactor,
            |_| {},
        )
        .await
        .unwrap();
        let out = res["output"].as_str().unwrap();
        assert!(!out.contains("leakedterminalkey1234"));
        assert!(out.contains("[REDACTED]"));
        assert!(out.contains("done"));

        // Cancellation kills sleeping process group promptly
        let cancel = CancellationToken::new();
        let c_bg = cancel.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(150)).await;
            c_bg.cancel();
        });
        let cancelled_res = exec_run_command(
            "sleep 30",
            tmp.path(),
            Some(30),
            cancel,
            &reg,
            &redactor,
            |_| {},
        )
        .await
        .unwrap();
        assert_eq!(cancelled_res["cancelled"], json!(true));
    }
}
