use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::brain::db::BrainDb;
use crate::brain::session_story::read_session_story;
use crate::brain::types::{AppSettings, BrainTier};
use crate::brain::{write_file_0600, BrainPaths};
use crate::error::{CoreError, CoreResult};
use crate::gate::classifier::validate_classifier_condition;
use crate::openrouter::sse::StreamEvent;
use crate::openrouter::{ChatRequest, LlmClient, WireMessage};
use crate::security::redactor::Redactor;
use crate::tools::steps::{StepItem, StepStatus};

const DREAM_IDLE_TIMEOUT: Duration = Duration::from_secs(60);
const DREAM_MAX_TOTAL_TIMEOUT: Duration = Duration::from_secs(180);

#[derive(Debug, Clone)]
pub struct DreamProgress {
    pub model_id: String,
    pub steps: Vec<StepItem>,
    pub chars_received: usize,
    pub running: bool,
}

fn dream_steps(active: usize, failed: Option<usize>, scan_label: &str, model_id: &str, chars: usize) -> Vec<StepItem> {
    let titles = [
        scan_label.to_string(),
        format!("Waiting for {model_id}"),
        if chars > 0 { format!("Streaming draft ({chars} chars)") } else { "Streaming draft".to_string() },
        "Parsing & saving Dream Report".to_string(),
    ];
    titles
        .into_iter()
        .enumerate()
        .map(|(idx, title)| {
            let status = if failed == Some(idx) {
                StepStatus::Failed
            } else if idx < active {
                StepStatus::Done
            } else if idx == active {
                StepStatus::InProgress
            } else {
                StepStatus::Pending
            };
            StepItem { title, status }
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DreamTriggerMode {
    #[default]
    Manual,
    OnIdle,
    OnSessionClose,
}

fn default_true() -> bool { true }
fn default_idle_minutes() -> u16 { 15 }
fn default_cooldown_minutes() -> u16 { 60 }
fn default_max_dream_sessions() -> u16 { 20 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DreamerConfig {
    #[serde(default)]
    pub trigger_mode: DreamTriggerMode,
    #[serde(default = "default_idle_minutes")]
    pub idle_minutes: u16,
    #[serde(default = "default_cooldown_minutes")]
    pub cooldown_minutes: u16,
    #[serde(default)]
    pub dreamer_model_id: Option<String>,
    #[serde(default = "default_true")]
    pub include_all_workspaces: bool,
    #[serde(default = "default_max_dream_sessions")]
    pub max_sessions_per_dream: u16,
    #[serde(default = "default_true")]
    pub include_tool_telemetry: bool,
    #[serde(default = "default_true")]
    pub propose_promotions: bool,
    #[serde(default = "default_true")]
    pub propose_merges: bool,
    #[serde(default = "default_true")]
    pub propose_forgets: bool,
    #[serde(default = "default_true")]
    pub propose_whitelist_rules: bool,
    #[serde(default)]
    pub custom_focus_prompt: Option<String>,
}

impl Default for DreamerConfig {
    fn default() -> Self {
        Self {
            trigger_mode: DreamTriggerMode::Manual,
            idle_minutes: default_idle_minutes(),
            cooldown_minutes: default_cooldown_minutes(),
            dreamer_model_id: None,
            include_all_workspaces: true,
            max_sessions_per_dream: default_max_dream_sessions(),
            include_tool_telemetry: true,
            propose_promotions: true,
            propose_merges: true,
            propose_forgets: true,
            propose_whitelist_rules: true,
            custom_focus_prompt: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DreamProposalStatus {
    Pending,
    Applied,
    Dismissed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DreamProposalKind {
    PromoteHabit {
        workspace_id: String,
        workspace_name: String,
        source_entry_id: Option<String>,
        summary: String,
        content: String,
        evidence_count: u32,
    },
    MergeOrUpdateStory {
        workspace_id: String,
        entry_id: String,
        new_summary: String,
        new_content: String,
        reason: String,
    },
    ForgetStale {
        tier: BrainTier,
        workspace_id: Option<String>,
        entry_id: String,
        reason: String,
    },
    SuggestWhitelistRule {
        workspace_id: String,
        tool_matcher: String,
        condition_kind: String,
        pattern: String,
        description: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DreamProposal {
    pub id: String,
    pub status: DreamProposalStatus,
    pub confidence: String,
    pub evidence: Vec<String>,
    #[serde(flatten)]
    pub action: DreamProposalKind,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DreamReport {
    pub id: String,
    pub created_at: String,
    pub model_id: String,
    pub workspaces_scanned: usize,
    pub sessions_scanned: usize,
    pub dream_log: String,
    pub proposals: Vec<DreamProposal>,
}

pub fn dream_report_path(paths: &BrainPaths) -> PathBuf {
    paths.root().join("dream_report.json")
}

pub fn load_latest_dream_report(paths: &BrainPaths) -> CoreResult<Option<DreamReport>> {
    let p = dream_report_path(paths);
    if !p.exists() {
        return Ok(None);
    }
    let raw = fs::read_to_string(p)?;
    let report: DreamReport = serde_json::from_str(&raw)?;
    Ok(Some(report))
}

pub fn save_dream_report(paths: &BrainPaths, report: &DreamReport) -> CoreResult<()> {
    let json = serde_json::to_string_pretty(report)?;
    write_file_0600(&dream_report_path(paths), json.as_bytes())
}

pub fn collect_corpus_digest(
    db: &BrainDb,
    paths: &BrainPaths,
    redactor: &Redactor,
    cfg: &DreamerConfig,
    active_workspace_id: Option<&str>,
) -> CoreResult<(String, usize, usize)> {
    let mut workspaces = db.list_workspaces()?;
    if !cfg.include_all_workspaces {
        if let Some(ws_id) = active_workspace_id {
            workspaces.retain(|w| w.id == ws_id);
        }
    }
    let promoted = db.list_brain_entries(BrainTier::Promoted, None)?;

    let mut out = String::from("# Global Promoted Habits\n");
    for p in promoted.iter().take(40) {
        out.push_str(&format!("- [{}] {}: {}\n", p.id, p.summary, p.content));
    }

    let mut all_convs = Vec::new();
    out.push_str("\n# Workspace Stories\n");
    for ws in &workspaces {
        out.push_str(&format!("\n## Workspace: {} (id={})\n", ws.name, ws.id));
        let entries = db.list_brain_entries(BrainTier::Story, Some(&ws.id))?;
        for e in entries.iter().take(40) {
            out.push_str(&format!(
                "- [{} | {} | updated={}] {}: {}\n",
                e.id, e.status.as_str(), e.updated_at, e.summary, e.content
            ));
        }
        if let Ok(convs) = db.list_conversations(&ws.id, None) {
            for c in convs {
                all_convs.push((ws.id.clone(), ws.name.clone(), c));
            }
        }
    }

    all_convs.sort_by(|a, b| b.2.updated_at.cmp(&a.2.updated_at));
    let max_sessions = cfg.max_sessions_per_dream.clamp(1, 100) as usize;
    let mut sessions_scanned = 0usize;
    let mut failed_cmds: HashMap<String, usize> = HashMap::new();

    out.push_str("\n# Recent Session Stories\n");
    for (ws_id, ws_name, conv) in all_convs.into_iter().take(max_sessions) {
        sessions_scanned += 1;
        if let Ok(Some(story_md)) = read_session_story(paths, &conv.id) {
            let clipped: String = story_md.chars().take(1200).collect();
            out.push_str(&format!(
                "\n### Session {} ({} / ws={}) [model={}]\n{}\n",
                conv.id,
                ws_name,
                ws_id,
                conv.model_id.as_deref().unwrap_or("default"),
                clipped
            ));
        }
        if cfg.include_tool_telemetry {
            collect_failed_command_telemetry(db, &conv.id, &ws_id, &mut failed_cmds);
        }
    }

    if cfg.include_tool_telemetry && !failed_cmds.is_empty() {
        out.push_str("\n# Repeated Command Failures / Friction\n");
        for (k, count) in failed_cmds.into_iter().filter(|(_, c)| *c >= 2).take(20) {
            out.push_str(&format!("- {k}: {count} failures\n"));
        }
    }

    Ok((redactor.redact(&out), workspaces.len(), sessions_scanned))
}

fn collect_failed_command_telemetry(
    db: &BrainDb,
    conv_id: &str,
    ws_id: &str,
    failed_cmds: &mut HashMap<String, usize>,
) {
    let Ok(runs) = db.list_tool_runs(conv_id) else { return; };
    for r in runs.iter().filter(|r| r.tool_name == "run_command" && r.status != "succeeded") {
        let cmd = serde_json::from_str::<Value>(&r.args_json)
            .ok()
            .and_then(|v| v.get("command").and_then(Value::as_str).map(str::to_string))
            .unwrap_or_default();
        let head: String = cmd.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
        if !head.is_empty() {
            *failed_cmds.entry(format!("{ws_id}::{head}")).or_insert(0) += 1;
        }
    }
}

pub async fn run_dream_pass(
    db: &BrainDb,
    paths: &BrainPaths,
    llm: &dyn LlmClient,
    redactor: &Redactor,
    settings: &AppSettings,
    active_workspace_id: Option<&str>,
    cancel: CancellationToken,
) -> CoreResult<DreamReport> {
    run_dream_pass_with_progress(
        db,
        paths,
        llm,
        redactor,
        settings,
        active_workspace_id,
        cancel,
        |_| {},
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn run_dream_pass_with_progress<F>(
    db: &BrainDb,
    paths: &BrainPaths,
    llm: &dyn LlmClient,
    redactor: &Redactor,
    settings: &AppSettings,
    active_workspace_id: Option<&str>,
    cancel: CancellationToken,
    on_progress: F,
) -> CoreResult<DreamReport>
where
    F: Fn(DreamProgress) + Send + Sync,
{
    let model_id = settings
        .dreamer
        .dreamer_model_id
        .as_deref()
        .or(settings.classifier_model_id.as_deref())
        .or(settings.default_model_id.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            CoreError::Validation(
                "Configure a Dreamer, Classifier, or Default OpenRouter model in Settings first.".into(),
            )
        })?
        .to_string();

    let emit = |active: usize, failed: Option<usize>, scan_label: &str, chars: usize, running: bool| {
        on_progress(DreamProgress {
            model_id: model_id.clone(),
            steps: dream_steps(active, failed, scan_label, &model_id, chars),
            chars_received: chars,
            running,
        });
    };

    let mut scan_label = "Scanning corpus (workspaces & sessions)".to_string();
    emit(0, None, &scan_label, 0, true);

    let (digest, workspaces_scanned, sessions_scanned) =
        collect_corpus_digest(db, paths, redactor, &settings.dreamer, active_workspace_id)?;
    scan_label = format!("Scanned corpus ({workspaces_scanned} ws · {sessions_scanned} sessions)");
    emit(1, None, &scan_label, 0, true);

    let focus = settings
        .dreamer
        .custom_focus_prompt
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|f| format!("\nUser Focus Area: {}\n", redactor.redact(f)))
        .unwrap_or_default();

    let sys = format!(
        "You are CrustAgent's offline Global Dreamer. Read the cross-conversation digest below and return ONLY valid JSON:\n\
         {{\"dream_log\":\"concise 100-220 word post-hoc observations across projects\",\
         \"proposals\":[{{\"confidence\":\"high|medium|low\",\"evidence\":[\"...\"],\"kind\":\"promote_habit|merge_or_update_story|forget_stale|suggest_whitelist_rule\",...}}]}}\n\
         Proposal schemas:\n\
         - promote_habit: workspace_id, workspace_name, source_entry_id (optional), summary (<12 words), content, evidence_count\n\
         - merge_or_update_story: workspace_id, entry_id, new_summary, new_content, reason\n\
         - forget_stale: tier (\"story\"|\"promoted\"), workspace_id (optional), entry_id, reason\n\
         - suggest_whitelist_rule: workspace_id, tool_matcher, condition_kind (\"path_prefix\"|\"command_prefix\"|\"web_host\"), pattern, description\n\
         Rules: never invent IDs; keep proposals high-signal (max 8); never include secrets.{focus}"
    );

    let req = ChatRequest {
        model: model_id.clone(),
        stream: true,
        tools: None,
        usage: None,
        reasoning: None,
        messages: vec![
            WireMessage { role: "system".into(), content: Some(sys), tool_calls: None, tool_call_id: None, reasoning_details: None },
            WireMessage { role: "user".into(), content: Some(digest), tool_calls: None, tool_call_id: None, reasoning_details: None },
        ],
    };

    let (tx, mut rx) = mpsc::channel(64);
    let mut raw_text = String::new();
    let mut reasoning_chars = 0usize;
    let mut last_emitted_chars = 0usize;
    let mut saw_first_chunk = false;
    let total_deadline = tokio::time::Instant::now() + DREAM_MAX_TOTAL_TIMEOUT;
    let stream_fut = llm.stream_chat(req, cancel.clone(), tx);
    let drain_fut = async {
        loop {
            let now = tokio::time::Instant::now();
            if now >= total_deadline {
                cancel.cancel();
                return Err(format!(
                    "Dreamer hit 180s total limit (model: {model_id}, received {} text / {reasoning_chars} reasoning chars)",
                    raw_text.len()
                ));
            }
            let wait_for = DREAM_IDLE_TIMEOUT.min(total_deadline - now);
            match tokio::time::timeout(wait_for, rx.recv()).await {
                Ok(Some(ev)) => {
                    match ev {
                        StreamEvent::TextDelta(t) => raw_text.push_str(&t),
                        StreamEvent::ReasoningDelta(r) => reasoning_chars += r.len(),
                        _ => continue,
                    }
                    let total_chars = raw_text.len() + reasoning_chars;
                    if !saw_first_chunk || total_chars.saturating_sub(last_emitted_chars) >= 200 {
                        saw_first_chunk = true;
                        last_emitted_chars = total_chars;
                        emit(2, None, &scan_label, total_chars, true);
                    }
                }
                Ok(None) => return Ok(()),
                Err(_) => {
                    cancel.cancel();
                    let detail = if raw_text.is_empty() && reasoning_chars == 0 {
                        "no bytes received — provider queued or unresponsive"
                    } else {
                        "stalled mid-stream"
                    };
                    return Err(format!(
                        "Dreamer idle-timed out after 60s ({detail}; model: {model_id}, {} text / {reasoning_chars} reasoning chars)",
                        raw_text.len()
                    ));
                }
            }
        }
    };
    let (stream_res, drain_res) = tokio::join!(stream_fut, drain_fut);
    if let Err(msg) = drain_res {
        let failed_step = if saw_first_chunk { 2 } else { 1 };
        emit(failed_step, Some(failed_step), &scan_label, raw_text.len() + reasoning_chars, false);
        return Err(CoreError::OpenRouterUpstream(msg));
    }
    if let Err(e) = stream_res {
        let failed_step = if saw_first_chunk { 2 } else { 1 };
        emit(failed_step, Some(failed_step), &scan_label, raw_text.len() + reasoning_chars, false);
        return Err(e);
    }

    let total_chars = raw_text.len() + reasoning_chars;
    emit(3, None, &scan_label, total_chars, true);

    let report = match parse_dream_response(
        &raw_text,
        &model_id,
        workspaces_scanned,
        sessions_scanned,
        &settings.dreamer,
        redactor,
    ) {
        Ok(r) => r,
        Err(e) => {
            emit(3, Some(3), &scan_label, total_chars, false);
            return Err(e);
        }
    };
    if let Err(e) = save_dream_report(paths, &report) {
        emit(3, Some(3), &scan_label, total_chars, false);
        return Err(e);
    }
    emit(4, None, &scan_label, total_chars, false);
    Ok(report)
}

pub fn parse_dream_response(
    raw: &str,
    model_id: &str,
    workspaces_scanned: usize,
    sessions_scanned: usize,
    cfg: &DreamerConfig,
    redactor: &Redactor,
) -> CoreResult<DreamReport> {
    let trimmed = raw
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();
    let val: Value = serde_json::from_str(trimmed).map_err(|e| {
        CoreError::OpenRouterUpstream(format!("Dreamer returned invalid JSON: {e}"))
    })?;
    let dream_log = redactor.redact(
        val.get("dream_log")
            .and_then(Value::as_str)
            .unwrap_or("No cross-conversation observations surfaced."),
    );

    let mut proposals = Vec::new();
    if let Some(arr) = val.get("proposals").and_then(Value::as_array) {
        for item in arr.iter().take(12) {
            let confidence = item.get("confidence").and_then(Value::as_str).unwrap_or("medium").to_string();
            let evidence: Vec<String> = item
                .get("evidence")
                .and_then(Value::as_array)
                .map(|e| e.iter().filter_map(Value::as_str).map(|s| redactor.redact(s)).collect())
                .unwrap_or_default();
            let Ok(action) = serde_json::from_value::<DreamProposalKind>(item.clone()) else {
                continue;
            };
            let allowed = match &action {
                DreamProposalKind::PromoteHabit { .. } => cfg.propose_promotions,
                DreamProposalKind::MergeOrUpdateStory { .. } => cfg.propose_merges,
                DreamProposalKind::ForgetStale { .. } => cfg.propose_forgets,
                DreamProposalKind::SuggestWhitelistRule {
                    tool_matcher,
                    condition_kind,
                    pattern,
                    ..
                } => {
                    cfg.propose_whitelist_rules
                        && validate_classifier_condition(tool_matcher, condition_kind, pattern, "allow").is_ok()
                }
            };
            if allowed {
                let id = format!("drm_{}", &Uuid::new_v4().simple().to_string()[..8]);
                proposals.push(DreamProposal {
                    id,
                    status: DreamProposalStatus::Pending,
                    confidence,
                    evidence,
                    action,
                });
            }
        }
    }

    Ok(DreamReport {
        id: format!("dream_{}", &Uuid::new_v4().simple().to_string()[..10]),
        created_at: Utc::now().to_rfc3339(),
        model_id: model_id.to_string(),
        workspaces_scanned,
        sessions_scanned,
        dream_log,
        proposals,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_dream_response_filters_overbroad_whitelist_rules() {
        let redactor = Redactor::new();
        let cfg = DreamerConfig::default();
        let raw = r#"```json
        {
          "dream_log": "Observed repeated cargo test runs.",
          "proposals": [
            {"confidence":"high","evidence":["3 sessions"],"kind":"suggest_whitelist_rule","workspace_id":"w1","tool_matcher":"run_command","condition_kind":"command_prefix","pattern":"*","description":"bad wildcard"},
            {"confidence":"high","evidence":["3 sessions"],"kind":"promote_habit","workspace_id":"w1","workspace_name":"Crust","source_entry_id":null,"summary":"Run cargo check after edits","content":"Always verify Rust edits","evidence_count":3}
          ]
        }
        ```"#;
        let report = parse_dream_response(raw, "test-model", 1, 3, &cfg, &redactor).unwrap();
        assert_eq!(report.proposals.len(), 1);
        assert!(matches!(report.proposals[0].action, DreamProposalKind::PromoteHabit { .. }));
    }

    #[test]
    fn digest_redacts_secrets_and_roundtrips_report() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = BrainPaths::from_root(tmp.path().join("brain"));
        fs::create_dir_all(paths.root()).unwrap();
        let db = BrainDb::open_in_memory().unwrap();
        let ws = db.add_or_get_workspace("Crust", "/tmp/c", None, false).unwrap();
        let redactor = Redactor::new();
        redactor.set_active_secret(Some("sk-or-v1-secretkey1234567890"));
        db.create_conversation(&ws.id, "C1", None).unwrap();

        let (digest, ws_count, sess_count) =
            collect_corpus_digest(&db, &paths, &redactor, &DreamerConfig::default(), Some(&ws.id)).unwrap();
        assert_eq!(ws_count, 1);
        assert_eq!(sess_count, 1);
        assert!(!digest.contains("secretkey1234567890"));

        let rep = DreamReport {
            id: "dream_1".into(),
            created_at: "2026-12-17T00:00:00Z".into(),
            model_id: "m".into(),
            workspaces_scanned: 1,
            sessions_scanned: 1,
            dream_log: "ok".into(),
            proposals: vec![],
        };
        save_dream_report(&paths, &rep).unwrap();
        let loaded = load_latest_dream_report(&paths).unwrap().unwrap();
        assert_eq!(loaded.id, "dream_1");
    }
}
