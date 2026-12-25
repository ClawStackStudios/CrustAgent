use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::error::{CoreError, CoreResult};
use crate::events::{EventSink, HarnessEvent};
use crate::security::redactor::Redactor;
use crate::tools::task_registry::{TaskOwner, TaskStatus};
use crate::tools::terminal::{exec_run_command_with_id_env, ActiveTerminalRegistry};
use crate::tools::ToolContext;

const MAX_WAIT_MS: u64 = 10_000;
const DAEMON_MAX_SECS: u64 = 600;

/// Execute `manage_task` tool strictly scoped to the calling conversation's agent tasks.
pub fn exec_manage_task(ctx: &ToolContext<'_>, args: &Value) -> CoreResult<Value> {
    let action = args
        .get("action")
        .and_then(Value::as_str)
        .ok_or_else(|| CoreError::Validation("missing required 'action'".into()))?;
    let tasks = ctx.terminals.tasks();

    match action {
        "list" => {
            let list = tasks.list_tasks(Some(ctx.workspace_id), Some(ctx.conversation_id), false);
            let agent_only: Vec<_> = list
                .into_iter()
                .filter(|t| t.owner == TaskOwner::Agent)
                .collect();
            Ok(json!({ "tasks": agent_only }))
        }
        "status" => {
            let id = req_task_id(args)?;
            let snap = tasks.get_task_for_conv(ctx.conversation_id, id)?;
            Ok(json!({ "task": snap }))
        }
        "kill" => {
            let id = req_task_id(args)?;
            let killed = tasks.kill_task_for_conv(ctx.conversation_id, id)?;
            Ok(json!({ "killed": killed, "task_id": id }))
        }
        other => Err(CoreError::Validation(format!(
            "unsupported manage_task action '{other}' (expected list, status, or kill)"
        ))),
    }
}

/// Run an agent shell command with upfront `task_id` registration, live `TerminalTaskUpdated`
/// / `TerminalTaskChunk` events, and optional `wait_ms` async background detachment.
#[allow(clippy::too_many_arguments)]
pub async fn run_agent_command_tracked<FC>(
    ctx: &ToolContext<'_>,
    command: &str,
    canonical_cwd: PathBuf,
    timeout_secs: Option<u64>,
    wait_ms: Option<u64>,
    is_daemon: bool,
    on_terminal_chunk: FC,
) -> CoreResult<Value>
where
    FC: Fn(&str) + Send + Sync + 'static,
{
    let task_id = Uuid::new_v4().to_string();
    let task_cancel = CancellationToken::new();
    let cmd_preview: String = ctx.redactor.redact(command).chars().take(240).collect();

    let snap = ctx.terminals.tasks().register_task(
        task_id.clone(),
        TaskOwner::Agent,
        ctx.workspace_id,
        Some(ctx.conversation_id),
        cmd_preview,
        is_daemon,
        task_cancel.clone(),
    )?;
    ctx.event_sink.emit(HarnessEvent::TerminalTaskUpdated { task: snap });

    let eff_timeout = if is_daemon && timeout_secs.is_none() {
        Some(DAEMON_MAX_SECS)
    } else {
        timeout_secs
    };

    let extra_env = crate::tools::git_attribution::resolve_env_for_run(
        &ctx.git_attribution,
        ctx.active_model_id,
        ctx.session_intent,
        &ctx.redactor,
    );

    if let Some(ms) = wait_ms {
        let clamped_wait = ms.min(MAX_WAIT_MS);
        return run_detached(
            task_id,
            command.to_string(),
            canonical_cwd,
            eff_timeout,
            clamped_wait,
            is_daemon,
            task_cancel,
            ctx.terminals.clone(),
            ctx.redactor.clone(),
            ctx.event_sink.clone(),
            extra_env,
            on_terminal_chunk,
        )
        .await;
    }

    let reg = ctx.terminals.clone();
    let sink = ctx.event_sink.clone();
    let tid = task_id.clone();
    let on_chunk = Arc::new(on_terminal_chunk);
    let out = exec_run_command_with_id_env(
        task_id.clone(),
        command,
        &canonical_cwd,
        eff_timeout,
        task_cancel,
        ctx.terminals,
        &ctx.redactor,
        &extra_env,
        move |chunk| {
            on_chunk(chunk);
            reg.tasks().append_output(&tid, chunk);
            sink.emit(HarnessEvent::TerminalTaskChunk {
                task_id: tid.clone(),
                chunk: chunk.to_string(),
            });
        },
    )
    .await?;

    let (status, exit_code) = classify_outcome(&out);
    if let Some(done) = ctx.terminals.tasks().finish_task(&task_id, status, exit_code) {
        ctx.event_sink.emit(HarnessEvent::TerminalTaskUpdated { task: done });
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
async fn run_detached<FC>(
    task_id: String,
    command: String,
    cwd: PathBuf,
    timeout_secs: Option<u64>,
    wait_ms: u64,
    is_daemon: bool,
    task_cancel: CancellationToken,
    reg: ActiveTerminalRegistry,
    redactor: Arc<Redactor>,
    sink: Arc<dyn EventSink>,
    extra_env: Vec<(String, String)>,
    on_terminal_chunk: FC,
) -> CoreResult<Value>
where
    FC: Fn(&str) + Send + Sync + 'static,
{
    let (done_tx, done_rx) = oneshot::channel::<CoreResult<Value>>();
    let tid_bg = task_id.clone();
    let reg_bg = reg.clone();
    let sink_bg = sink.clone();
    let on_chunk = Arc::new(on_terminal_chunk);

    tokio::spawn(async move {
        let tid_c = tid_bg.clone();
        let reg_c = reg_bg.clone();
        let sink_c = sink_bg.clone();
        let res = exec_run_command_with_id_env(
            tid_bg.clone(),
            &command,
            &cwd,
            timeout_secs,
            task_cancel,
            &reg_bg,
            &redactor,
            &extra_env,
            move |chunk| {
                on_chunk(chunk);
                reg_c.tasks().append_output(&tid_c, chunk);
                sink_c.emit(HarnessEvent::TerminalTaskChunk {
                    task_id: tid_c.clone(),
                    chunk: chunk.to_string(),
                });
            },
        )
        .await;

        let (status, exit_code) = match &res {
            Ok(val) => classify_outcome(val),
            Err(_) => (TaskStatus::Killed, None),
        };
        if let Some(done) = reg_bg.tasks().finish_task(&tid_bg, status, exit_code) {
            sink_bg.emit(HarnessEvent::TerminalTaskUpdated { task: done });
        }
        let _ = done_tx.send(res);
    });

    match tokio::time::timeout(Duration::from_millis(wait_ms), done_rx).await {
        Ok(Ok(res)) => res,
        Ok(Err(_)) => Err(CoreError::Cancelled),
        Err(_) => {
            let output_so_far = reg
                .tasks()
                .list_tasks(None, None, false)
                .into_iter()
                .find(|t| t.task_id == task_id)
                .map(|t| t.output_tail)
                .unwrap_or_default();
            Ok(json!({
                "task_id": task_id,
                "command_id": task_id,
                "status": "running",
                "detached": true,
                "is_daemon": is_daemon,
                "output_so_far": output_so_far,
                "message": "Command is still running in background. Use manage_task(action='status'|'kill', task_id) to inspect or stop it."
            }))
        }
    }
}

pub fn classify_outcome(out: &Value) -> (TaskStatus, Option<i32>) {
    if out["timed_out"].as_bool() == Some(true) {
        return (TaskStatus::TimedOut, out["exit_code"].as_i64().map(|v| v as i32));
    }
    if out["cancelled"].as_bool() == Some(true) {
        return (TaskStatus::Killed, out["exit_code"].as_i64().map(|v| v as i32));
    }
    (TaskStatus::Exited, out["exit_code"].as_i64().map(|v| v as i32))
}

fn req_task_id(args: &Value) -> CoreResult<&str> {
    args.get("task_id")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| CoreError::Validation("missing required 'task_id'".into()))
}
