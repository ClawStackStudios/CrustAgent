use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

use crate::brain::db::BrainDb;
use crate::brain::types::{
    AllowedDirRecord, AppSettings, ClassifierConditionRecord, PermissionMode,
    PermissionRuleRecord, WorkspaceRecord,
};
use crate::gate::classifier::validate_classifier_condition;
use crate::error::{CoreError, CoreResult};
use crate::security::web_policy::{
    normalize_web_pattern, WebPermissionRuleRecord, WebRuleAction,
};

impl BrainDb {
    pub fn add_or_get_workspace(
        &self,
        name: &str,
        canonical_root: &str,
        git_common_dir: Option<&str>,
        is_worktree: bool,
    ) -> CoreResult<WorkspaceRecord> {
        self.with_conn(|conn| {
            let existing: Option<WorkspaceRecord> = conn
                .query_row(
                    "SELECT id, name, root_path, git_common_dir, is_worktree, COALESCE(permission_mode_override, permission_mode), hooks_trusted, created_at
                     FROM workspaces WHERE root_path = ?1",
                    params![canonical_root],
                    map_workspace,
                )
                .optional()?;
            if let Some(ws) = existing {
                return Ok(ws);
            }

            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO workspaces (id, name, root_path, git_common_dir, is_worktree, permission_mode, hooks_trusted, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, NULL, 0, ?6)",
                params![id, name, canonical_root, git_common_dir, is_worktree as i64, now],
            )?;
            Ok(WorkspaceRecord {
                id,
                name: name.to_string(),
                root_path: canonical_root.to_string(),
                git_common_dir: git_common_dir.map(str::to_string),
                is_worktree,
                permission_mode: None,
                hooks_trusted: false,
                created_at: now,
            })
        })
    }

    pub fn list_workspaces(&self) -> CoreResult<Vec<WorkspaceRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, name, root_path, git_common_dir, is_worktree, COALESCE(permission_mode_override, permission_mode), hooks_trusted, created_at
                 FROM workspaces ORDER BY created_at DESC",
            )?;
            let rows = stmt.query_map([], map_workspace)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn get_workspace(&self, workspace_id: &str) -> CoreResult<WorkspaceRecord> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, name, root_path, git_common_dir, is_worktree, COALESCE(permission_mode_override, permission_mode), hooks_trusted, created_at
                 FROM workspaces WHERE id = ?1",
                params![workspace_id],
                map_workspace,
            )
            .optional()?
            .ok_or_else(|| CoreError::NotFound(format!("workspace {workspace_id}")))
        })
    }

    pub fn update_workspace_permission_mode(
        &self,
        workspace_id: &str,
        mode: Option<PermissionMode>,
    ) -> CoreResult<WorkspaceRecord> {
        self.with_conn(|conn| {
            let override_str = mode.map(|m| m.as_str());
            let legacy_str = match mode {
                Some(PermissionMode::Secure) => Some("secure"),
                Some(PermissionMode::Turbo) => Some("turbo"),
                _ => None,
            };
            let affected = conn.execute(
                "UPDATE workspaces SET permission_mode = ?2, permission_mode_override = ?3 WHERE id = ?1",
                params![workspace_id, legacy_str, override_str],
            )?;
            if affected == 0 {
                return Err(CoreError::NotFound(format!("workspace {workspace_id}")));
            }
            Ok(())
        })?;
        self.get_workspace(workspace_id)
    }

    pub fn set_workspace_hooks_trusted(
        &self,
        workspace_id: &str,
        trusted: bool,
    ) -> CoreResult<WorkspaceRecord> {
        self.with_conn(|conn| {
            let affected = conn.execute(
                "UPDATE workspaces SET hooks_trusted = ?2 WHERE id = ?1",
                params![workspace_id, trusted as i64],
            )?;
            if affected == 0 {
                return Err(CoreError::NotFound(format!("workspace {workspace_id}")));
            }
            Ok(())
        })?;
        self.get_workspace(workspace_id)
    }

    pub fn delete_workspace(&self, workspace_id: &str) -> CoreResult<Vec<String>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare("SELECT id FROM conversations WHERE workspace_id = ?1")?;
            let conv_ids: Vec<String> = stmt
                .query_map(params![workspace_id], |r| r.get(0))?
                .collect::<Result<Vec<_>, _>>()?;
            drop(stmt);

            let affected =
                conn.execute("DELETE FROM workspaces WHERE id = ?1", params![workspace_id])?;
            if affected == 0 {
                return Err(CoreError::NotFound(format!("workspace {workspace_id}")));
            }
            Ok(conv_ids)
        })
    }

    pub fn add_allowed_dir(
        &self,
        workspace_id: &str,
        canonical_path: &str,
    ) -> CoreResult<AllowedDirRecord> {
        self.with_conn(|conn| {
            let existing: Option<AllowedDirRecord> = conn
                .query_row(
                    "SELECT id, workspace_id, canonical_path, added_at FROM workspace_allowed_dirs
                     WHERE workspace_id = ?1 AND canonical_path = ?2",
                    params![workspace_id, canonical_path],
                    |r| {
                        Ok(AllowedDirRecord {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            canonical_path: r.get(2)?,
                            added_at: r.get(3)?,
                        })
                    },
                )
                .optional()?;
            if let Some(dir) = existing {
                return Ok(dir);
            }
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO workspace_allowed_dirs (id, workspace_id, canonical_path, added_at) VALUES (?1, ?2, ?3, ?4)",
                params![id, workspace_id, canonical_path, now],
            )?;
            Ok(AllowedDirRecord {
                id,
                workspace_id: workspace_id.to_string(),
                canonical_path: canonical_path.to_string(),
                added_at: now,
            })
        })
    }

    pub fn list_allowed_dirs(&self, workspace_id: &str) -> CoreResult<Vec<AllowedDirRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, workspace_id, canonical_path, added_at FROM workspace_allowed_dirs
                 WHERE workspace_id = ?1 ORDER BY added_at ASC",
            )?;
            let rows = stmt.query_map(params![workspace_id], |r| {
                Ok(AllowedDirRecord {
                    id: r.get(0)?,
                    workspace_id: r.get(1)?,
                    canonical_path: r.get(2)?,
                    added_at: r.get(3)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn remove_allowed_dir(&self, dir_id: &str) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "DELETE FROM workspace_allowed_dirs WHERE id = ?1",
                params![dir_id],
            )?;
            Ok(())
        })
    }

    pub fn add_permission_rule(
        &self,
        workspace_id: &str,
        rule_type: &str,
        pattern: &str,
    ) -> CoreResult<PermissionRuleRecord> {
        self.with_conn(|conn| {
            let existing: Option<PermissionRuleRecord> = conn
                .query_row(
                    "SELECT id, workspace_id, rule_type, pattern, created_at FROM permission_rules
                     WHERE workspace_id = ?1 AND rule_type = ?2 AND pattern = ?3",
                    params![workspace_id, rule_type, pattern],
                    |r| {
                        Ok(PermissionRuleRecord {
                            id: r.get(0)?,
                            workspace_id: r.get(1)?,
                            rule_type: r.get(2)?,
                            pattern: r.get(3)?,
                            created_at: r.get(4)?,
                        })
                    },
                )
                .optional()?;
            if let Some(rule) = existing {
                return Ok(rule);
            }
            let id = Uuid::new_v4().to_string();
            let now = Utc::now().to_rfc3339();
            conn.execute(
                "INSERT INTO permission_rules (id, workspace_id, rule_type, pattern, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, workspace_id, rule_type, pattern, now],
            )?;
            Ok(PermissionRuleRecord {
                id,
                workspace_id: workspace_id.to_string(),
                rule_type: rule_type.to_string(),
                pattern: pattern.to_string(),
                created_at: now,
            })
        })
    }

    pub fn list_permission_rules(
        &self,
        workspace_id: &str,
    ) -> CoreResult<Vec<PermissionRuleRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, workspace_id, rule_type, pattern, created_at FROM permission_rules
                 WHERE workspace_id = ?1 ORDER BY created_at ASC",
            )?;
            let rows = stmt.query_map(params![workspace_id], |r| {
                Ok(PermissionRuleRecord {
                    id: r.get(0)?,
                    workspace_id: r.get(1)?,
                    rule_type: r.get(2)?,
                    pattern: r.get(3)?,
                    created_at: r.get(4)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn delete_permission_rule(&self, rule_id: &str) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "DELETE FROM permission_rules WHERE id = ?1",
                params![rule_id],
            )?;
            Ok(())
        })
    }

    pub fn get_setting_json(&self, key: &str) -> CoreResult<Option<String>> {
        self.with_conn(|conn| {
            Ok(conn
                .query_row(
                    "SELECT value_json FROM app_settings WHERE key = ?1",
                    params![key],
                    |r| r.get(0),
                )
                .optional()?)
        })
    }

    pub fn set_setting_json(&self, key: &str, value_json: &str) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO app_settings (key, value_json) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
                params![key, value_json],
            )?;
            Ok(())
        })
    }

    pub fn load_app_settings(&self) -> CoreResult<AppSettings> {
        match self.get_setting_json("app_settings")? {
            Some(raw) => Ok(serde_json::from_str(&raw).unwrap_or_default()),
            None => Ok(AppSettings::default()),
        }
    }

    pub fn save_app_settings(&self, settings: &AppSettings) -> CoreResult<()> {
        let json = serde_json::to_string(settings)?;
        self.set_setting_json("app_settings", &json)
    }

    pub fn upsert_web_permission_rule(
        &self,
        workspace_id: Option<&str>,
        action: WebRuleAction,
        raw_pattern: &str,
    ) -> CoreResult<WebPermissionRuleRecord> {
        let pattern = normalize_web_pattern(raw_pattern)?;
        let scope_key = workspace_id.unwrap_or("").to_string();
        let now = Utc::now().to_rfc3339();
        let id = Uuid::new_v4().to_string();

        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO web_permission_rules (id, workspace_id, scope_key, action, pattern, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(scope_key, pattern) DO UPDATE SET action = excluded.action, created_at = excluded.created_at",
                params![id, workspace_id, scope_key, action.as_str(), pattern, now],
            )?;
            let rec = conn.query_row(
                "SELECT id, workspace_id, action, pattern, created_at
                 FROM web_permission_rules WHERE scope_key = ?1 AND pattern = ?2",
                params![scope_key, pattern],
                map_web_rule,
            )?;
            Ok(rec)
        })
    }

    pub fn list_web_permission_rules(
        &self,
        workspace_id: Option<&str>,
    ) -> CoreResult<Vec<WebPermissionRuleRecord>> {
        self.with_conn(|conn| match workspace_id {
            Some(ws_id) => {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, action, pattern, created_at
                     FROM web_permission_rules
                     WHERE workspace_id IS NULL OR workspace_id = ?1
                     ORDER BY action ASC, pattern ASC",
                )?;
                let rows = stmt.query_map(params![ws_id], map_web_rule)?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?)
            }
            None => {
                let mut stmt = conn.prepare(
                    "SELECT id, workspace_id, action, pattern, created_at
                     FROM web_permission_rules
                     WHERE workspace_id IS NULL
                     ORDER BY action ASC, pattern ASC",
                )?;
                let rows = stmt.query_map([], map_web_rule)?;
                Ok(rows.collect::<Result<Vec<_>, _>>()?)
            }
        })
    }

    pub fn delete_web_permission_rule(&self, rule_id: &str) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "DELETE FROM web_permission_rules WHERE id = ?1",
                params![rule_id],
            )?;
            Ok(())
        })
    }

    pub fn add_classifier_condition(
        &self,
        workspace_id: Option<&str>,
        tool_matcher: &str,
        condition_kind: &str,
        pattern: &str,
        action: &str,
        description: &str,
    ) -> CoreResult<ClassifierConditionRecord> {
        validate_classifier_condition(tool_matcher, condition_kind, pattern, action)?;
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let tm = tool_matcher.trim();
        let pat = pattern.trim();
        let desc = description.trim();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO classifier_conditions (id, workspace_id, tool_matcher, condition_kind, pattern, action, description, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![id, workspace_id, tm, condition_kind, pat, action, desc, now],
            )?;
            Ok(ClassifierConditionRecord {
                id,
                workspace_id: workspace_id.map(str::to_string),
                tool_matcher: tm.to_string(),
                condition_kind: condition_kind.to_string(),
                pattern: pat.to_string(),
                action: action.to_string(),
                description: desc.to_string(),
                created_at: now,
            })
        })
    }

    pub fn list_classifier_conditions(
        &self,
        workspace_id: Option<&str>,
    ) -> CoreResult<Vec<ClassifierConditionRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, workspace_id, tool_matcher, condition_kind, pattern, action, description, created_at
                 FROM classifier_conditions
                 WHERE workspace_id IS NULL OR (?1 IS NOT NULL AND workspace_id = ?1)
                 ORDER BY created_at ASC",
            )?;
            let rows = stmt.query_map(params![workspace_id], map_classifier_condition)?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn delete_classifier_condition(&self, id: &str) -> CoreResult<()> {
        self.with_conn(|conn| {
            conn.execute("DELETE FROM classifier_conditions WHERE id = ?1", params![id])?;
            Ok(())
        })
    }
}

fn map_web_rule(r: &rusqlite::Row<'_>) -> rusqlite::Result<WebPermissionRuleRecord> {
    let action_raw: String = r.get(2)?;
    Ok(WebPermissionRuleRecord {
        id: r.get(0)?,
        workspace_id: r.get(1)?,
        action: WebRuleAction::parse(&action_raw).unwrap_or(WebRuleAction::Deny),
        pattern: r.get(3)?,
        created_at: r.get(4)?,
    })
}

fn map_classifier_condition(r: &rusqlite::Row<'_>) -> rusqlite::Result<ClassifierConditionRecord> {
    Ok(ClassifierConditionRecord {
        id: r.get(0)?,
        workspace_id: r.get(1)?,
        tool_matcher: r.get(2)?,
        condition_kind: r.get(3)?,
        pattern: r.get(4)?,
        action: r.get(5)?,
        description: r.get(6)?,
        created_at: r.get(7)?,
    })
}

fn map_workspace(r: &rusqlite::Row<'_>) -> rusqlite::Result<WorkspaceRecord> {
    let mode_raw: Option<String> = r.get(5)?;
    Ok(WorkspaceRecord {
        id: r.get(0)?,
        name: r.get(1)?,
        root_path: r.get(2)?,
        git_common_dir: r.get(3)?,
        is_worktree: r.get::<_, i64>(4)? != 0,
        permission_mode: mode_raw.as_deref().and_then(PermissionMode::parse),
        hooks_trusted: r.get::<_, i64>(6)? != 0,
        created_at: r.get(7)?,
    })
}
