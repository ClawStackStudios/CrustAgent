use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::Utc;
use rusqlite::{params, Connection};

use crate::brain::{set_file_0600, BrainPaths};
use crate::error::{CoreError, CoreResult};

const LATEST_MIGRATION_VERSION: i64 = 11;

const MIGRATION_009_MEMORY_TRANSFER_CONTRAST: &str = r#"
ALTER TABLE memory_nodes ADD COLUMN relational_signature   TEXT NULL;
ALTER TABLE memory_nodes ADD COLUMN contrast_attempted     TEXT NULL;
ALTER TABLE memory_nodes ADD COLUMN contrast_failed_why    TEXT NULL;
ALTER TABLE memory_nodes ADD COLUMN contrast_resolved_with TEXT NULL;
ALTER TABLE memory_nodes ADD COLUMN mapping_note           TEXT NULL;

DROP TABLE IF EXISTS memory_fts;
CREATE VIRTUAL TABLE memory_fts USING fts5(
    node_id UNINDEXED,
    title,
    relational_signature,
    content,
    contrast_failed_why,
    shaped_mechanism,
    shaped_breaks_if,
    tokenize = 'unicode61 remove_diacritics 2',
    prefix = '1 2 3'
);
INSERT INTO memory_fts (
    node_id, title, relational_signature, content,
    contrast_failed_why, shaped_mechanism, shaped_breaks_if
)
SELECT
    id, title, COALESCE(relational_signature, ''), content,
    COALESCE(contrast_failed_why, ''),
    COALESCE(shaped_mechanism, ''),
    COALESCE(shaped_breaks_if, '')
FROM memory_nodes;
"#;

const MIGRATION_008_MEMORY_GRAPH: &str = r#"
CREATE TABLE IF NOT EXISTS memory_nodes (
    id                 TEXT PRIMARY KEY,
    workspace_id       TEXT NULL,
    conversation_id    TEXT NULL,
    tier               TEXT NOT NULL CHECK(tier IN ('active', 'draft', 'consolidated', 'ltm', 'dream_residue', 'dissolved')),
    register           TEXT NOT NULL CHECK(register IN ('story', 'decision', 'pattern', 'learning', 'constraint', 'dream_learning', 'active_context')),
    retrieval_state    TEXT NOT NULL CHECK(retrieval_state IN ('permastore', 'hot', 'warm', 'cold', 'silent', 'parked')),
    source_origin      TEXT NOT NULL CHECK(source_origin IN ('self', 'user', 'collaborative')),
    title              TEXT NOT NULL,
    content            TEXT NOT NULL,
    salience           INTEGER NOT NULL DEFAULT 1 CHECK(salience BETWEEN 1 AND 3),
    valence            TEXT NOT NULL DEFAULT 'neutral' CHECK(valence IN ('positive', 'negative', 'mixed', 'neutral')),
    script_match       TEXT NULL,
    weight             REAL NOT NULL DEFAULT 0,
    pinned             INTEGER NOT NULL DEFAULT 0 CHECK(pinned IN (0, 1)),
    woven_state        TEXT NULL,
    awaiting_condition TEXT NULL,
    shaped_mechanism   TEXT NULL,
    shaped_breaks_if   TEXT NULL,
    shaped_tax         TEXT NULL,
    anchor_path        TEXT NULL,
    git_hash           TEXT NULL,
    first_observed_at  TEXT NOT NULL,
    last_validated_at  TEXT NOT NULL,
    embedding          BLOB NULL,
    embedding_model    TEXT NULL
);
CREATE INDEX IF NOT EXISTS idx_memory_nodes_state ON memory_nodes(retrieval_state, pinned);
CREATE INDEX IF NOT EXISTS idx_memory_nodes_tier ON memory_nodes(tier, register);

CREATE TABLE IF NOT EXISTS memory_edges (
    id           TEXT PRIMARY KEY,
    from_id      TEXT NOT NULL REFERENCES memory_nodes(id) ON DELETE CASCADE,
    to_id        TEXT NOT NULL REFERENCES memory_nodes(id) ON DELETE CASCADE,
    relation     TEXT NOT NULL CHECK(relation IN ('derived_from', 'validates', 'contradicts', 'merges_into', 'supersedes', 'relates_to', 'reconsolidates', 'cue_for')),
    valid_from   TEXT NOT NULL,
    valid_until  TEXT NULL,
    note         TEXT NULL,
    created_at   TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_memory_edges_from ON memory_edges(from_id, relation);
CREATE INDEX IF NOT EXISTS idx_memory_edges_to ON memory_edges(to_id, relation);

CREATE VIRTUAL TABLE IF NOT EXISTS memory_fts USING fts5(
    node_id UNINDEXED,
    title,
    content,
    shaped_mechanism,
    shaped_breaks_if,
    tokenize = 'unicode61 remove_diacritics 2',
    prefix = '1 2 3'
);
"#;

const MIGRATION_007_AUTOMATIONS: &str = r#"
CREATE TABLE IF NOT EXISTS automations (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    prompt TEXT NOT NULL,
    model_id TEXT NULL,
    conversation_mode TEXT NOT NULL DEFAULT 'same' CHECK(conversation_mode IN ('same', 'new')),
    target_conversation_id TEXT NULL,
    cadence TEXT NOT NULL DEFAULT 'daily' CHECK(cadence IN ('hourly', 'daily', 'weekday', 'weekly', 'custom')),
    time_hhmm TEXT NOT NULL DEFAULT '09:00',
    cron_expr TEXT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    last_run_at TEXT NULL,
    next_run_at TEXT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS automation_runs (
    id TEXT PRIMARY KEY,
    automation_id TEXT NOT NULL REFERENCES automations(id) ON DELETE CASCADE,
    conversation_id TEXT NULL,
    status TEXT NOT NULL CHECK(status IN ('running', 'succeeded', 'failed', 'skipped')),
    summary TEXT NULL,
    started_at TEXT NOT NULL,
    finished_at TEXT NULL
);
CREATE INDEX IF NOT EXISTS idx_automations_due ON automations(enabled, next_run_at);
CREATE INDEX IF NOT EXISTS idx_automation_runs_auto ON automation_runs(automation_id, started_at DESC);
"#;

const MIGRATION_006_PERMISSION_PRESETS: &str = r#"
ALTER TABLE workspaces ADD COLUMN permission_mode_override TEXT NULL CHECK(permission_mode_override IS NULL OR permission_mode_override IN ('request_review', 'secure', 'default', 'turbo'));
"#;

const MIGRATION_005_GOALS_AND_CUSTOMIZATIONS: &str = r#"
ALTER TABLE conversations ADD COLUMN goal_status TEXT NOT NULL DEFAULT 'inactive' CHECK(goal_status IN ('inactive', 'active', 'paused', 'completed', 'cancelled'));
ALTER TABLE conversations ADD COLUMN goal_prompt TEXT NULL;
ALTER TABLE conversations ADD COLUMN goal_continuations INTEGER NOT NULL DEFAULT 0;
ALTER TABLE conversations ADD COLUMN goal_started_at TEXT NULL;
ALTER TABLE conversations ADD COLUMN plan_mode TEXT NOT NULL DEFAULT 'inactive' CHECK(plan_mode IN ('inactive', 'locked', 'awaiting_proceed'));
"#;

const MIGRATION_004_GOVERNANCE_AND_ARTIFACTS: &str = r#"
CREATE TABLE IF NOT EXISTS classifier_conditions (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    tool_matcher TEXT NOT NULL,
    condition_kind TEXT NOT NULL CHECK(condition_kind IN ('path_prefix', 'command_prefix', 'command_regex', 'web_host')),
    pattern TEXT NOT NULL,
    action TEXT NOT NULL CHECK(action IN ('allow', 'deny')),
    description TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_classifier_conditions_ws ON classifier_conditions(workspace_id, created_at ASC);
ALTER TABLE workspaces ADD COLUMN hooks_trusted INTEGER NOT NULL DEFAULT 0;
ALTER TABLE artifacts ADD COLUMN artifact_kind TEXT NOT NULL DEFAULT 'general' CHECK(artifact_kind IN ('general', 'task_list', 'walkthrough', 'plan'));
ALTER TABLE artifacts ADD COLUMN push_to_user INTEGER NOT NULL DEFAULT 0;
"#;

const MIGRATION_003_CHRONOLOGY_AND_ARTIFACTS: &str = r#"
ALTER TABLE conversations ADD COLUMN session_mode TEXT NOT NULL DEFAULT 'normal'
    CHECK(session_mode IN ('normal', 'reconstruction_locked', 'reconstruction_awaiting_confirm'));
ALTER TABLE conversations ADD COLUMN session_intent TEXT NULL;
ALTER TABLE artifacts ADD COLUMN summary TEXT NOT NULL DEFAULT '';
ALTER TABLE brain_entries ADD COLUMN conversation_id TEXT NULL REFERENCES conversations(id) ON DELETE SET NULL;
ALTER TABLE brain_entries ADD COLUMN artifact_refs_json TEXT NOT NULL DEFAULT '[]';
CREATE INDEX IF NOT EXISTS idx_brain_entries_conv ON brain_entries(conversation_id);
"#;

const MIGRATION_002_WEB_PERMISSIONS: &str = r#"
CREATE TABLE IF NOT EXISTS web_permission_rules (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    scope_key TEXT NOT NULL,
    action TEXT NOT NULL CHECK(action IN ('allow', 'deny')),
    pattern TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE(scope_key, pattern)
);

CREATE INDEX IF NOT EXISTS idx_web_perm_rules_scope ON web_permission_rules(scope_key, action);
"#;

const MIGRATION_001_INITIAL: &str = r#"
CREATE TABLE IF NOT EXISTS workspaces (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    root_path TEXT NOT NULL UNIQUE,
    git_common_dir TEXT NULL,
    is_worktree INTEGER NOT NULL DEFAULT 0,
    permission_mode TEXT NULL CHECK(permission_mode IS NULL OR permission_mode IN ('secure', 'turbo')),
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS workspace_allowed_dirs (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    canonical_path TEXT NOT NULL,
    added_at TEXT NOT NULL,
    UNIQUE(workspace_id, canonical_path)
);

CREATE TABLE IF NOT EXISTS conversations (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    model_id TEXT NULL,
    turn_count INTEGER NOT NULL DEFAULT 0,
    tool_call_count INTEGER NOT NULL DEFAULT 0,
    last_story_write_tool_count INTEGER NOT NULL DEFAULT 0,
    last_reflect_tool_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS messages (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    seq INTEGER NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    reasoning TEXT NULL,
    reasoning_details_json TEXT NULL,
    tool_calls_json TEXT NULL,
    tool_call_id TEXT NULL,
    prompt_tokens INTEGER NULL,
    completion_tokens INTEGER NULL,
    status TEXT NOT NULL DEFAULT 'complete' CHECK(status IN ('complete', 'cancelled', 'interrupted')),
    created_at TEXT NOT NULL,
    UNIQUE(conversation_id, seq)
);

CREATE TABLE IF NOT EXISTS tool_runs (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    message_id TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    provider_call_id TEXT NOT NULL,
    call_index INTEGER NOT NULL,
    tool_name TEXT NOT NULL,
    tool_summary TEXT NOT NULL,
    args_json TEXT NOT NULL,
    result_json TEXT NULL,
    gate_decision TEXT NOT NULL,
    status TEXT NOT NULL,
    duration_ms INTEGER NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS compaction_checkpoints (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    up_to_message_id TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    up_to_seq INTEGER NOT NULL,
    summary_markdown TEXT NOT NULL,
    token_estimate INTEGER NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS artifacts (
    id TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    filename TEXT NOT NULL,
    title TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    UNIQUE(conversation_id, filename COLLATE NOCASE)
);

CREATE TABLE IF NOT EXISTS permission_rules (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    rule_type TEXT NOT NULL,
    pattern TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE(workspace_id, rule_type, pattern)
);

CREATE TABLE IF NOT EXISTS brain_entries (
    id TEXT PRIMARY KEY,
    tier TEXT NOT NULL CHECK(tier IN ('story', 'promoted')),
    workspace_id TEXT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    status TEXT NOT NULL DEFAULT 'open' CHECK(status IN ('open', 'verified')),
    summary TEXT NOT NULL,
    content TEXT NOT NULL,
    source_project TEXT NULL,
    source_entry_id TEXT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    last_verified_at TEXT NULL,
    CHECK((tier = 'story' AND workspace_id IS NOT NULL) OR (tier = 'promoted' AND workspace_id IS NULL))
);

CREATE TABLE IF NOT EXISTS brain_file_state (
    target_key TEXT PRIMARY KEY,
    dirty INTEGER NOT NULL DEFAULT 0,
    last_hash TEXT NOT NULL,
    rendered_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS custom_nudges (
    id TEXT PRIMARY KEY,
    workspace_id TEXT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    prompt TEXT NOT NULL,
    cadence_type TEXT NOT NULL CHECK(cadence_type IN ('turns', 'tool_calls')),
    cadence_value INTEGER NOT NULL CHECK(cadence_value >= 1),
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS nudge_fire_state (
    conversation_id TEXT NOT NULL REFERENCES conversations(id) ON DELETE CASCADE,
    nudge_key TEXT NOT NULL,
    last_fired_count INTEGER NOT NULL,
    PRIMARY KEY (conversation_id, nudge_key)
);

CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_conversations_ws_updated ON conversations(workspace_id, updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_messages_conv_seq ON messages(conversation_id, seq ASC);
CREATE INDEX IF NOT EXISTS idx_tool_runs_conv_created ON tool_runs(conversation_id, created_at ASC);
CREATE INDEX IF NOT EXISTS idx_checkpoints_conv_seq ON compaction_checkpoints(conversation_id, up_to_seq DESC);
CREATE INDEX IF NOT EXISTS idx_artifacts_conv_updated ON artifacts(conversation_id, updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_brain_entries_tier_ws ON brain_entries(tier, workspace_id, created_at ASC);
CREATE INDEX IF NOT EXISTS idx_perm_rules_ws ON permission_rules(workspace_id);
CREATE INDEX IF NOT EXISTS idx_allowed_dirs_ws ON workspace_allowed_dirs(workspace_id);
"#;

const MIGRATION_010_CONVERSATION_ARCHIVE: &str = r#"
ALTER TABLE conversations ADD COLUMN archived_at TEXT NULL;
CREATE INDEX IF NOT EXISTS idx_conversations_archived ON conversations(workspace_id, archived_at, updated_at DESC);
"#;

const MIGRATION_011_CONVERSATION_REASONING_EFFORT: &str = r#"
ALTER TABLE conversations ADD COLUMN reasoning_effort TEXT NOT NULL DEFAULT 'low' CHECK(reasoning_effort IN ('default', 'off', 'low', 'medium', 'high'));
"#;

#[derive(Clone)]
pub struct BrainDb {
    conn: Arc<Mutex<Connection>>,
}

impl BrainDb {
    pub fn open_paths(paths: &BrainPaths) -> CoreResult<Self> {
        paths.bootstrap()?;
        Self::open_file(&paths.db_path())
    }

    pub fn open_file(path: &Path) -> CoreResult<Self> {
        let conn = Connection::open(path)?;
        set_file_0600(path)?;
        configure_connection(&conn)?;
        run_migrations(&conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn open_in_memory() -> CoreResult<Self> {
        let conn = Connection::open_in_memory()?;
        configure_connection(&conn)?;
        run_migrations(&conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn with_conn<F, T>(&self, f: F) -> CoreResult<T>
    where
        F: FnOnce(&mut Connection) -> CoreResult<T>,
    {
        let mut guard = self
            .conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        f(&mut guard)
    }

    /// Best-effort WAL truncate checkpoint called on graceful desktop exit.
    pub fn checkpoint_truncate(&self) {
        let _ = self.with_conn(|conn| {
            conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
            Ok(())
        });
    }

    /// Cold-boot crash recovery: marks orphaned `running` tool_runs as `cancelled`
    /// and inserts synthetic `role: "tool"` messages for any dangling assistant tool_call_ids
    /// so follow-up OpenRouter calls never HTTP 400 on missing tool results.
    pub fn recover_interrupted_runs(&self) -> CoreResult<usize> {
        self.with_conn(|conn| {
            let tx = conn.transaction()?;
            let updated_runs = tx.execute(
                "UPDATE tool_runs SET status = 'cancelled', result_json = COALESCE(result_json, '{\"error\":\"Interrupted by unexpected shutdown\"}') WHERE status = 'running'",
                [],
            )?;

            // Inspect any assistant messages that have tool_calls_json and ensure every call id has a tool response
            let mut stmt = tx.prepare(
                "SELECT id, conversation_id, seq, tool_calls_json FROM messages WHERE role = 'assistant' AND tool_calls_json IS NOT NULL",
            )?;
            let rows: Vec<(String, String, i64, String)> = stmt
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            drop(stmt);

            let paused_goals = tx.execute(
                "UPDATE conversations SET goal_status = 'paused', updated_at = ?1 WHERE goal_status = 'active'",
                params![Utc::now().to_rfc3339()],
            )?;
            let mut repaired = updated_runs + paused_goals;
            for (_msg_id, conv_id, _seq, calls_json) in rows {
                let calls: Vec<serde_json::Value> =
                    serde_json::from_str(&calls_json).unwrap_or_default();
                for call in calls {
                    let Some(call_id) = call.get("id").and_then(|v| v.as_str()) else {
                        continue;
                    };
                    let exists: i64 = tx.query_row(
                        "SELECT COUNT(1) FROM messages WHERE conversation_id = ?1 AND role = 'tool' AND tool_call_id = ?2",
                        params![conv_id, call_id],
                        |r| r.get(0),
                    )?;
                    if exists == 0 {
                        let next_seq: i64 = tx.query_row(
                            "SELECT COALESCE(MAX(seq), 0) + 1 FROM messages WHERE conversation_id = ?1",
                            params![conv_id],
                            |r| r.get(0),
                        )?;
                        let now = Utc::now().to_rfc3339();
                        tx.execute(
                            "INSERT INTO messages (id, conversation_id, seq, role, content, tool_call_id, status, created_at)
                             VALUES (?1, ?2, ?3, 'tool', ?4, ?5, 'interrupted', ?6)",
                            params![
                                uuid::Uuid::new_v4().to_string(),
                                conv_id,
                                next_seq,
                                "{\"error\":\"Interrupted by unexpected shutdown\"}",
                                call_id,
                                now
                            ],
                        )?;
                        repaired += 1;
                    }
                }
            }
            tx.commit()?;
            Ok(repaired)
        })
    }
}

fn configure_connection(conn: &Connection) -> CoreResult<()> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;
         PRAGMA secure_delete = ON;
         PRAGMA temp_store = MEMORY;",
    )?;
    Ok(())
}

fn run_migrations(conn: &Connection) -> CoreResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;

    let current: i64 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |r| r.get(0),
    )?;

    if current > LATEST_MIGRATION_VERSION {
        return Err(CoreError::Database(format!(
            "database schema version ({current}) is newer than this binary ({LATEST_MIGRATION_VERSION}); refusing to downgrade"
        )));
    }

    let migrations: &[(i64, &str, &str)] = &[
        (1, "001_initial", MIGRATION_001_INITIAL),
        (2, "002_web_permissions", MIGRATION_002_WEB_PERMISSIONS),
        (3, "003_chronology_and_artifacts", MIGRATION_003_CHRONOLOGY_AND_ARTIFACTS),
        (4, "004_governance_and_artifacts", MIGRATION_004_GOVERNANCE_AND_ARTIFACTS),
        (5, "005_goals_and_customizations", MIGRATION_005_GOALS_AND_CUSTOMIZATIONS),
        (6, "006_permission_presets", MIGRATION_006_PERMISSION_PRESETS),
        (7, "007_automations", MIGRATION_007_AUTOMATIONS),
        (8, "008_memory_graph", MIGRATION_008_MEMORY_GRAPH),
        (9, "009_memory_transfer_contrast", MIGRATION_009_MEMORY_TRANSFER_CONTRAST),
        (10, "010_conversation_archive", MIGRATION_010_CONVERSATION_ARCHIVE),
        (11, "011_conversation_reasoning_effort", MIGRATION_011_CONVERSATION_REASONING_EFFORT),
    ];

    for &(version, name, sql) in migrations {
        if current < version {
            apply_migration(conn, version, name, sql)?;
        }
    }

    Ok(())
}

fn apply_migration(conn: &Connection, version: i64, name: &str, sql: &str) -> CoreResult<()> {
    conn.execute_batch("BEGIN IMMEDIATE;")?;
    let apply = (|| -> CoreResult<()> {
        conn.execute_batch(sql)?;
        conn.execute(
            "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, ?3)",
            params![version, name, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    })();
    match apply {
        Ok(()) => {
            conn.execute_batch("COMMIT;")?;
            Ok(())
        }
        Err(e) => {
            let _ = conn.execute_batch("ROLLBACK;");
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::types::{GoalStatus, PlanMode};

    #[test]
    fn migration_005_and_cold_boot_pause_active_goals() {
        let db = BrainDb::open_in_memory().unwrap();
        let ws = db.add_or_get_workspace("ws", "/tmp/ws-goal-test", None, false).unwrap();
        let conv = db.create_conversation(&ws.id, "Goal Test", None).unwrap();
        assert_eq!(conv.goal_status, GoalStatus::Inactive);
        assert_eq!(conv.plan_mode, PlanMode::Inactive);

        let active = db.set_goal_state(&conv.id, GoalStatus::Active, Some("Ship it"), 3, Some("2026-01-01T00:00:00Z")).unwrap();
        assert_eq!(active.goal_status, GoalStatus::Active);
        let bumped = db.increment_goal_continuations(&conv.id).unwrap();
        assert_eq!(bumped.goal_continuations, 4);
        let planned = db.set_plan_mode(&conv.id, PlanMode::Locked).unwrap();
        assert_eq!(planned.plan_mode, PlanMode::Locked);

        let repaired = db.recover_interrupted_runs().unwrap();
        assert!(repaired >= 1);
        let after = db.get_conversation(&conv.id).unwrap();
        assert_eq!(after.goal_status, GoalStatus::Paused);
    }

    #[test]
    fn migration_011_reasoning_effort_default_and_isolation() {
        use crate::brain::types::ReasoningEffort;
        let db = BrainDb::open_in_memory().unwrap();
        let ws = db.add_or_get_workspace("ws", "/tmp/ws-reasoning-test", None, false).unwrap();
        let conv_a = db.create_conversation(&ws.id, "Chat A", None).unwrap();
        let conv_b = db.create_conversation(&ws.id, "Chat B", None).unwrap();

        assert_eq!(conv_a.reasoning_effort, ReasoningEffort::Low);
        assert_eq!(conv_b.reasoning_effort, ReasoningEffort::Low);

        let updated_a = db
            .set_conversation_reasoning_effort(&conv_a.id, ReasoningEffort::High)
            .unwrap();
        assert_eq!(updated_a.reasoning_effort, ReasoningEffort::High);

        let fetched_a = db.get_conversation(&conv_a.id).unwrap();
        let fetched_b = db.get_conversation(&conv_b.id).unwrap();
        assert_eq!(fetched_a.reasoning_effort, ReasoningEffort::High);
        assert_eq!(fetched_b.reasoning_effort, ReasoningEffort::Low);
    }
}
