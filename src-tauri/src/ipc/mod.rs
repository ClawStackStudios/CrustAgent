pub mod automation_cmds;
pub mod brain_cmds;
pub mod chat_cmds;
pub mod dream_cmds;
pub mod fs_cmds;
pub mod pty_cmds;
pub mod settings_cmds;
pub mod workspace_cmds;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use serde::Serialize;
use tauri::ipc::Channel;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crustagent_core::brain::db::BrainDb;
use crustagent_core::brain::story::BrainService;
use crustagent_core::brain::BrainPaths;
use crustagent_core::error::{CoreError, RedactedError};
use crustagent_core::events::{EventSink, HarnessEvent};
use crustagent_core::gate::GateCoordinator;
use crustagent_core::loop_engine::LoopEngine;
use crustagent_core::openrouter::decisions::DecisionsClient;
use crustagent_core::openrouter::models::ModelInfo;
use crustagent_core::openrouter::{LlmClient, OpenRouterClient};
use crustagent_core::security::keyring::SecretStore;
use crustagent_core::security::redactor::Redactor;
use crustagent_core::security::vault::HybridSecretStore;
use crustagent_core::tools::terminal::ActiveTerminalRegistry;

pub type IpcResult<T> = Result<T, RedactedError>;

pub fn map_err(err: CoreError, redactor: &Redactor) -> RedactedError {
    err.into_redacted(redactor)
}

/// Tauri v2 `Channel<HarnessEvent>` event sink with 25ms delta coalescing for
/// `text_delta`, `reasoning_delta`, and `tool_call_output_delta` (flushing immediately
/// before any control event) so high-speed SSE streams stay 60fps on WebKitGTK.
pub struct TauriChannelSink {
    tx: mpsc::UnboundedSender<HarnessEvent>,
    channel_slot: Arc<RwLock<Option<Channel<HarnessEvent>>>>,
}

impl TauriChannelSink {
    pub fn spawn() -> Arc<Self> {
        let (tx, mut rx) = mpsc::unbounded_channel::<HarnessEvent>();
        let channel_slot: Arc<RwLock<Option<Channel<HarnessEvent>>>> = Arc::new(RwLock::new(None));
        let slot_bg = channel_slot.clone();

        tauri::async_runtime::spawn(async move {
            let mut pending: Option<HarnessEvent> = None;
            let mut interval = tokio::time::interval(Duration::from_millis(25));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            loop {
                tokio::select! {
                    maybe_ev = rx.recv() => {
                        let Some(ev) = maybe_ev else { break; };
                        match (&mut pending, ev) {
                            (
                                Some(HarnessEvent::TextDelta { conversation_id: c1, turn_id: t1, seq: s1, delta: d1 }),
                                HarnessEvent::TextDelta { conversation_id: c2, turn_id: t2, seq: s2, delta: d2 },
                            ) if *c1 == c2 && *t1 == t2 => {
                                d1.push_str(&d2);
                                *s1 = s2;
                            }
                            (
                                Some(HarnessEvent::ReasoningDelta { conversation_id: c1, turn_id: t1, seq: s1, delta: d1 }),
                                HarnessEvent::ReasoningDelta { conversation_id: c2, turn_id: t2, seq: s2, delta: d2 },
                            ) if *c1 == c2 && *t1 == t2 => {
                                d1.push_str(&d2);
                                *s1 = s2;
                            }
                            (
                                Some(HarnessEvent::ToolCallOutputDelta { conversation_id: c1, turn_id: t1, tool_run_id: r1, seq: s1, chunk: d1 }),
                                HarnessEvent::ToolCallOutputDelta { conversation_id: c2, turn_id: t2, tool_run_id: r2, seq: s2, chunk: d2 },
                            ) if *c1 == c2 && *t1 == t2 && *r1 == r2 => {
                                d1.push_str(&d2);
                                *s1 = s2;
                            }
                            (_, ev @ (HarnessEvent::TextDelta { .. } | HarnessEvent::ReasoningDelta { .. } | HarnessEvent::ToolCallOutputDelta { .. })) => {
                                if let Some(prev) = pending.take() {
                                    send_to_channel(&slot_bg, prev);
                                }
                                pending = Some(ev);
                            }
                            (_, ctrl_ev) => {
                                if let Some(prev) = pending.take() {
                                    send_to_channel(&slot_bg, prev);
                                }
                                send_to_channel(&slot_bg, ctrl_ev);
                            }
                        }
                    }
                    _ = interval.tick() => {
                        if let Some(prev) = pending.take() {
                            send_to_channel(&slot_bg, prev);
                        }
                    }
                }
            }
        });

        Arc::new(Self { tx, channel_slot })
    }

    pub fn bind_channel(&self, channel: Channel<HarnessEvent>) {
        let mut guard = self
            .channel_slot
            .write()
            .unwrap_or_else(|p| p.into_inner());
        *guard = Some(channel);
    }

    pub fn unbind_channel(&self) {
        if let Ok(mut guard) = self.channel_slot.write() {
            *guard = None;
        }
    }
}

fn send_to_channel(slot: &RwLock<Option<Channel<HarnessEvent>>>, ev: HarnessEvent) {
    if let Ok(guard) = slot.read() {
        if let Some(ch) = guard.as_ref() {
            let _ = ch.send(ev);
        }
    }
}

impl EventSink for TauriChannelSink {
    fn emit(&self, event: HarnessEvent) {
        let _ = self.tx.send(event);
    }
}

pub struct AppState {
    pub paths: BrainPaths,
    pub db: BrainDb,
    pub brain: BrainService,
    pub redactor: Arc<Redactor>,
    pub secrets: Arc<dyn SecretStore>,
    pub llm: Arc<dyn LlmClient>,
    pub decisions: Arc<dyn DecisionsClient>,
    pub gate: GateCoordinator,
    pub terminals: ActiveTerminalRegistry,
    pub loop_engine: LoopEngine,
    pub event_sink: Arc<TauriChannelSink>,
    pub models_cache: RwLock<Vec<ModelInfo>>,
    pub decision_models_cache: RwLock<Vec<ModelInfo>>,
    pub shutdown_token: CancellationToken,
    shutdown_started: AtomicBool,
    pub dream_running: AtomicBool,
}

impl AppState {
    pub fn bootstrap(redactor: Arc<Redactor>) -> Result<Self, String> {
        let paths = BrainPaths::default_home().map_err(|e| e.to_string())?;
        let db = BrainDb::open_paths(&paths).map_err(|e| e.to_string())?;
        let _ = db.recover_interrupted_runs();

        let secrets: Arc<dyn SecretStore> =
            Arc::new(HybridSecretStore::new(&paths, redactor.clone()));
        let openrouter =
            Arc::new(OpenRouterClient::new(secrets.clone(), redactor.clone()).map_err(|e| e.to_string())?);
        let llm: Arc<dyn LlmClient> = openrouter.clone();
        let decisions: Arc<dyn DecisionsClient> = openrouter;
        let brain = BrainService::new(db.clone(), paths.clone(), redactor.clone());
        let gate = GateCoordinator::new(db.clone());
        let terminals = ActiveTerminalRegistry::default();
        let event_sink = TauriChannelSink::spawn();
        let shutdown_token = CancellationToken::new();

        let loop_engine = LoopEngine::new(
            db.clone(),
            paths.clone(),
            brain.clone(),
            llm.clone(),
            gate.clone(),
            terminals.clone(),
            redactor.clone(),
            event_sink.clone(),
            shutdown_token.clone(),
        )
        .with_decisions(decisions.clone());

        let cached_models: Vec<ModelInfo> = db
            .get_setting_json("openrouter_models_cache")
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let cached_decision_models: Vec<ModelInfo> = db
            .get_setting_json("openrouter_decision_models_cache")
            .ok()
            .flatten()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();

        let models_for_sched = cached_models.clone();
        automation_cmds::spawn_scheduler(
            db.clone(),
            loop_engine.clone(),
            redactor.clone(),
            shutdown_token.clone(),
            move |model_id| {
                models_for_sched
                    .iter()
                    .find(|m| m.id == model_id)
                    .map(|m| (m.context_length, m.supports_tools))
                    .unwrap_or((128_000, true))
            },
        );

        Ok(Self {
            paths,
            db,
            brain,
            redactor,
            secrets,
            llm,
            decisions,
            gate,
            terminals,
            loop_engine,
            event_sink,
            models_cache: RwLock::new(cached_models),
            decision_models_cache: RwLock::new(cached_decision_models),
            shutdown_token,
            shutdown_started: AtomicBool::new(false),
            dream_running: AtomicBool::new(false),
        })
    }

    /// Idempotent graceful shutdown:
    /// 1. Unbind UI event channel so no writes hit a closing WebView.
    /// 2. Cancel all active turns, unblock pending permission gates, and signal child terminal groups.
    /// 3. Drain up to 1.5s so terminal process groups (`SIGTERM` -> `SIGKILL` -> `wait`) and active turns unwind.
    /// 4. Pause any active `/goal`s / mark remaining `running` tool runs cancelled, then WAL-truncate SQLite.
    /// 5. Lock vault / wipe active secret from RAM.
    pub fn graceful_shutdown(&self) {
        if self.shutdown_started.swap(true, Ordering::SeqCst) {
            return;
        }
        self.event_sink.unbind_channel();
        self.loop_engine.cancel_all();
        self.gate.cancel_all();
        self.terminals.kill_all();

        let deadline = std::time::Instant::now() + Duration::from_millis(1500);
        while (self.loop_engine.active_turn_count() > 0 || self.terminals.active_count() > 0)
            && std::time::Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(25));
        }

        let _ = self.db.recover_interrupted_runs();
        self.db.checkpoint_truncate();
        let _ = tauri::async_runtime::block_on(tokio::time::timeout(
            Duration::from_millis(200),
            self.secrets.lock_vault(),
        ));
        self.redactor.set_active_secret(None);
    }

    pub fn lookup_model(&self, model_id: &str) -> (u64, bool) {
        if let Ok(guard) = self.models_cache.read() {
            if let Some(m) = guard.iter().find(|m| m.id == model_id) {
                return (m.context_length, m.supports_tools);
            }
        }
        (128_000, true)
    }
}

#[derive(Debug, Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub license: String,
    pub brain_dir: String,
    pub platform: String,
}

#[tauri::command]
pub fn ping(app: tauri::AppHandle, state: tauri::State<'_, AppState>) -> AppInfo {
    AppInfo {
        name: app.package_info().name.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        license: env!("CARGO_PKG_LICENSE").to_string(),
        brain_dir: state.paths.root().display().to_string(),
        platform: std::env::consts::OS.to_string(),
    }
}

#[tauri::command]
pub fn subscribe_events(
    state: tauri::State<'_, AppState>,
    on_event: Channel<HarnessEvent>,
) {
    state.event_sink.bind_channel(on_event);
}
