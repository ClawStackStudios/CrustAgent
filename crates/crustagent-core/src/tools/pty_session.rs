use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use chrono::Utc;
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};
use serde::Serialize;
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};

pub const MAX_USER_PTYS_GLOBAL: usize = 12;
const MAX_WRITE_BYTES: usize = 64 * 1024;
const MAX_REPLAY_BYTES: usize = 128 * 1024;
const READ_BUF_BYTES: usize = 8 * 1024;
const FLUSH_INTERVAL_MS: u64 = 20;

#[derive(Debug, Clone, Serialize)]
pub struct PtySnapshot {
    pub pty_id: String,
    pub workspace_id: String,
    pub conversation_id: Option<String>,
    pub shell: String,
    pub cwd: String,
    pub cols: u16,
    pub rows: u16,
    pub alive: bool,
    pub started_at: String,
    pub replay_b64: String,
}

struct PtyEntry {
    snapshot: PtySnapshot,
    replay_bytes: Vec<u8>,
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
}

/// Manages ephemeral, RAM-only interactive **user** PTY sessions.
/// Never exposed to agent tools and never written to SQLite or disk.
#[derive(Clone, Default)]
pub struct PtyRegistry {
    sessions: Arc<Mutex<HashMap<String, PtyEntry>>>,
}

impl PtyRegistry {
    #[allow(clippy::too_many_arguments)]
    pub fn spawn<FO, FE>(
        &self,
        workspace_id: &str,
        conversation_id: Option<&str>,
        canonical_cwd: &Path,
        cols: u16,
        rows: u16,
        on_output: FO,
        on_exit: FE,
    ) -> CoreResult<PtySnapshot>
    where
        FO: Fn(&str, &str) + Send + Sync + 'static,
        FE: Fn(&str, Option<i32>) + Send + Sync + 'static,
    {
        if !canonical_cwd.is_dir() {
            return Err(CoreError::Validation(format!(
                "PTY cwd '{}' is not an existing directory",
                canonical_cwd.display()
            )));
        }
        let cols = cols.clamp(10, 500);
        let rows = rows.clamp(5, 200);

        {
            let map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
            if map.len() >= MAX_USER_PTYS_GLOBAL {
                return Err(CoreError::Validation(format!(
                    "maximum of {MAX_USER_PTYS_GLOBAL} concurrent user terminals reached"
                )));
            }
        }

        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| CoreError::Io(format!("failed to open PTY: {e}")))?;

        let shell = default_shell();
        let mut cmd = CommandBuilder::new(&shell);
        cmd.cwd(canonical_cwd);
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        // Scrub CrustAgent/OpenRouter secrets from interactive user shells
        for (k, _) in std::env::vars() {
            let upper = k.to_ascii_uppercase();
            if upper == "OPENROUTER_API_KEY" || upper.starts_with("CRUSTAGENT_") {
                cmd.env_remove(&k);
            }
        }

        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|e| CoreError::Io(format!("failed to spawn shell '{shell}': {e}")))?;
        drop(pair.slave);

        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|e| CoreError::Io(format!("failed to clone PTY reader: {e}")))?;
        let writer = pair
            .master
            .take_writer()
            .map_err(|e| CoreError::Io(format!("failed to take PTY writer: {e}")))?;

        let pty_id = format!("pty-{}", Uuid::new_v4().simple());
        let snapshot = PtySnapshot {
            pty_id: pty_id.clone(),
            workspace_id: workspace_id.to_string(),
            conversation_id: conversation_id.map(str::to_string),
            shell,
            cwd: canonical_cwd.display().to_string(),
            cols,
            rows,
            alive: true,
            started_at: Utc::now().to_rfc3339(),
            replay_b64: String::new(),
        };

        {
            let mut map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
            map.insert(
                pty_id.clone(),
                PtyEntry {
                    snapshot: snapshot.clone(),
                    replay_bytes: Vec::new(),
                    master: pair.master,
                    writer,
                    child,
                },
            );
        }

        let (tx, mut rx) = mpsc::channel::<Vec<u8>>(128);
        std::thread::spawn(move || {
            let mut buf = [0u8; READ_BUF_BYTES];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                if tx.blocking_send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });

        let sessions = self.sessions.clone();
        let tid = pty_id.clone();
        tokio::spawn(async move {
            let mut batch: Vec<u8> = Vec::new();
            let mut tick = tokio::time::interval(Duration::from_millis(FLUSH_INTERVAL_MS));
            tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    maybe_bytes = rx.recv() => {
                        match maybe_bytes {
                            Some(chunk) => batch.extend_from_slice(&chunk),
                            None => {
                                flush_raw_batch(&sessions, &tid, &mut batch, &on_output);
                                break;
                            }
                        }
                    }
                    _ = tick.tick() => {
                        flush_raw_batch(&sessions, &tid, &mut batch, &on_output);
                    }
                }
            }
            let exit_code = {
                let mut map = sessions.lock().unwrap_or_else(|p| p.into_inner());
                map.get_mut(&tid).and_then(|e| {
                    e.snapshot.alive = false;
                    e.child.wait().ok().map(|st| st.exit_code() as i32)
                })
            };
            on_exit(&tid, exit_code);
        });

        Ok(snapshot)
    }

    pub fn write(&self, pty_id: &str, data: &[u8]) -> CoreResult<()> {
        if data.len() > MAX_WRITE_BYTES {
            return Err(CoreError::Validation(format!(
                "PTY write exceeds {} KiB limit",
                MAX_WRITE_BYTES / 1024
            )));
        }
        let mut map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        let entry = map
            .get_mut(pty_id)
            .ok_or_else(|| CoreError::NotFound(format!("PTY '{pty_id}'")))?;
        entry
            .writer
            .write_all(data)
            .map_err(|e| CoreError::Io(format!("PTY write failed: {e}")))?;
        entry
            .writer
            .flush()
            .map_err(|e| CoreError::Io(format!("PTY flush failed: {e}")))?;
        Ok(())
    }

    pub fn resize(&self, pty_id: &str, cols: u16, rows: u16) -> CoreResult<()> {
        let cols = cols.clamp(10, 500);
        let rows = rows.clamp(5, 200);
        let mut map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        let entry = map
            .get_mut(pty_id)
            .ok_or_else(|| CoreError::NotFound(format!("PTY '{pty_id}'")))?;
        entry
            .master
            .resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(|e| CoreError::Io(format!("PTY resize failed: {e}")))?;
        entry.snapshot.cols = cols;
        entry.snapshot.rows = rows;
        Ok(())
    }

    pub fn list(&self, workspace_id: Option<&str>) -> Vec<PtySnapshot> {
        let map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
        let mut out: Vec<PtySnapshot> = map
            .values()
            .filter(|e| workspace_id.is_none_or(|w| e.snapshot.workspace_id == w))
            .map(|e| {
                let mut s = e.snapshot.clone();
                s.replay_b64 = B64.encode(&e.replay_bytes);
                s
            })
            .collect();
        out.sort_by(|a, b| b.started_at.cmp(&a.started_at));
        out
    }

    pub fn close(&self, pty_id: &str) -> CoreResult<bool> {
        let entry = {
            let mut map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
            map.remove(pty_id)
        };
        let Some(mut e) = entry else {
            return Ok(false);
        };
        let _ = e.child.kill();
        let _ = e.child.wait();
        Ok(true)
    }

    pub fn kill_all(&self) {
        let entries: Vec<PtyEntry> = {
            let mut map = self.sessions.lock().unwrap_or_else(|p| p.into_inner());
            map.drain().map(|(_, v)| v).collect()
        };
        for mut e in entries {
            let _ = e.child.kill();
        }
    }
}

fn flush_raw_batch<FO>(
    sessions: &Arc<Mutex<HashMap<String, PtyEntry>>>,
    pty_id: &str,
    batch: &mut Vec<u8>,
    on_output: &FO,
) where
    FO: Fn(&str, &str),
{
    if batch.is_empty() {
        return;
    }
    let encoded = B64.encode(&batch);
    {
        let mut map = sessions.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(entry) = map.get_mut(pty_id) {
            entry.replay_bytes.extend_from_slice(batch);
            if entry.replay_bytes.len() > MAX_REPLAY_BYTES {
                let drop_n = entry.replay_bytes.len() - MAX_REPLAY_BYTES;
                entry.replay_bytes.drain(..drop_n);
            }
        }
    }
    batch.clear();
    on_output(pty_id, &encoded);
}

fn default_shell() -> String {
    #[cfg(unix)]
    {
        std::env::var("SHELL")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "/bin/sh".into())
    }
    #[cfg(windows)]
    {
        std::env::var("COMSPEC")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "cmd.exe".into())
    }
}
