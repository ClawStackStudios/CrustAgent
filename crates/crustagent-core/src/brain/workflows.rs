use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::brain::customizations::{fm_value, split_frontmatter};
use crate::brain::plugins::{discover_plugins, safe_plugin_subpath, substitute_plugin_vars};
use crate::brain::types::PermissionMode;
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowSummary {
    pub name: String,
    pub scope: String, // "global" | "workspace" | "plugin"
    pub plugin_name: Option<String>,
    pub description: String,
    pub argument_hint: Option<String>,
    pub has_turbo: bool,
    pub has_turbo_all: bool,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct LoadedWorkflow {
    pub summary: WorkflowSummary,
    pub body: String,
    pub turbo_steps: Vec<usize>,
    pub turbo_all: bool,
}

impl LoadedWorkflow {
    /// Format workflow as a structured prompt strictly respecting workspace `Secure / Turbo` mode (`D3`).
    pub fn format_for_context(&self, permission_mode: PermissionMode, args: Option<&str>) -> String {
        let mode_note = match permission_mode {
            PermissionMode::RequestReview => {
                "Workspace permission mode is REQUEST REVIEW: `// turbo` and `// turbo-all` annotations are ADVISORY ONLY—every terminal command requires explicit approval."
            }
            PermissionMode::Secure => {
                "Workspace permission mode is DEFAULT (SECURE): `// turbo` and `// turbo-all` annotations in this workflow are ADVISORY ONLY and never bypass confirmation gates, Hard Safety Floor, or Workspace/Web boundaries."
            }
            PermissionMode::Turbo => {
                "Workspace permission mode is TURBO: safe workspace commands still obey Hard Safety Floor, `.git/**`, `.crustagent/**`, and Boundary gates."
            }
        };
        let args_line = args
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|a| format!("\nUser Arguments: {a}"))
            .unwrap_or_default();
        format!(
            "<ACTIVE_WORKFLOW name=\"/{}\" scope=\"{}\" path=\"{}\" permission_mode=\"{}\">\n{}\n{}\n\n{}\n</ACTIVE_WORKFLOW>",
            self.summary.name,
            self.summary.scope,
            self.summary.path,
            permission_mode.as_str(),
            mode_note,
            args_line,
            self.body
        )
    }
}

pub fn discover_workflows(paths: &BrainPaths, workspace_root: &Path) -> Vec<WorkflowSummary> {
    let mut by_name: HashMap<String, WorkflowSummary> = HashMap::new();

    // 1. Enabled plugins (namespaced `<plugin>:<name>`)
    for plugin in discover_plugins(paths, workspace_root) {
        if !plugin.enabled {
            continue;
        }
        let plugin_root = PathBuf::from(&plugin.root_path);
        let wf_dir = plugin_root.join("workflows");
        if safe_plugin_subpath(&plugin_root, &wf_dir).is_none() {
            continue;
        }
        collect_workflows_dir(
            &wf_dir,
            "plugin",
            Some((&plugin.name, &plugin_root)),
            &mut by_name,
        );
    }

    // 2. Global (`~/.crustagent/workflows/*.md`)
    collect_workflows_dir(&paths.global_workflows_dir(), "global", None, &mut by_name);

    // 3. Workspace (`<workspace>/.crustagent/workflows/*.md`, highest precedence)
    let ws_wf = workspace_root.join(".crustagent").join("workflows");
    collect_workflows_dir(&ws_wf, "workspace", None, &mut by_name);

    let mut list: Vec<WorkflowSummary> = by_name.into_values().collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

pub fn load_workflow_by_name(
    paths: &BrainPaths,
    workspace_root: &Path,
    workflow_name: &str,
) -> CoreResult<LoadedWorkflow> {
    let target = workflow_name.trim().trim_start_matches('/').to_ascii_lowercase();
    let workflows = discover_workflows(paths, workspace_root);
    let summary = workflows
        .into_iter()
        .find(|w| w.name.to_ascii_lowercase() == target)
        .ok_or_else(|| CoreError::NotFound(format!("workflow '{workflow_name}'")))?;

    let raw = fs::read_to_string(&summary.path)?;
    let (_, body_raw) = split_frontmatter(&raw);
    let mut body = body_raw.trim().to_string();

    if let Some(plugin_name) = &summary.plugin_name {
        if let Some(plugin) = discover_plugins(paths, workspace_root)
            .into_iter()
            .find(|p| &p.name == plugin_name)
        {
            body = substitute_plugin_vars(
                &body,
                Path::new(&plugin.root_path),
                Path::new(&plugin.data_path),
            );
        }
    }

    let (turbo_all, turbo_steps) = parse_turbo_annotations(&body);
    Ok(LoadedWorkflow {
        summary,
        body,
        turbo_steps,
        turbo_all,
    })
}

fn collect_workflows_dir(
    dir: &Path,
    scope: &str,
    plugin_ctx: Option<(&str, &Path)>,
    by_name: &mut HashMap<String, WorkflowSummary>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    paths.sort();

    for path in paths {
        let canon = if let Some((_, plugin_root)) = plugin_ctx {
            let Some(c) = safe_plugin_subpath(plugin_root, &path) else {
                continue;
            };
            c
        } else {
            let Ok(c) = fs::canonicalize(&path) else {
                continue;
            };
            c
        };
        if !canon.is_file() {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&canon) else {
            continue;
        };
        let (fm, body) = split_frontmatter(&raw);
        let stem = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("workflow")
            .to_string();
        let name = if let Some((plugin_name, _)) = plugin_ctx {
            format!("{plugin_name}:{stem}")
        } else {
            stem
        };
        let description = fm
            .and_then(|t| fm_value(t, "description"))
            .unwrap_or_else(|| "Custom CrustAgent workflow".to_string());
        let argument_hint = fm.and_then(|t| fm_value(t, "argument-hint"));
        let (has_turbo_all, turbo_steps) = parse_turbo_annotations(body);

        by_name.insert(
            name.to_ascii_lowercase(),
            WorkflowSummary {
                name,
                scope: scope.to_string(),
                plugin_name: plugin_ctx.map(|(p, _)| p.to_string()),
                description,
                argument_hint,
                has_turbo: !turbo_steps.is_empty(),
                has_turbo_all,
                path: canon.display().to_string(),
            },
        );
    }
}

fn parse_turbo_annotations(body: &str) -> (bool, Vec<usize>) {
    let mut turbo_all = false;
    let mut turbo_steps = Vec::new();
    let mut next_is_turbo = false;
    let mut step_idx = 0usize;

    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed == "// turbo-all" {
            turbo_all = true;
            continue;
        }
        if trimmed == "// turbo" {
            next_is_turbo = true;
            continue;
        }
        if !trimmed.is_empty() {
            let is_step = trimmed.starts_with("- ")
                || trimmed.starts_with("* ")
                || trimmed
                    .split_once('.')
                    .map(|(num, _)| !num.is_empty() && num.chars().all(|c| c.is_ascii_digit()))
                    .unwrap_or(false);
            if is_step {
                step_idx += 1;
                if next_is_turbo {
                    turbo_steps.push(step_idx);
                }
                next_is_turbo = false;
            } else if !trimmed.starts_with('#') {
                next_is_turbo = false;
            }
        }
    }
    (turbo_all, turbo_steps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn discovers_global_workspace_and_plugin_workflows_with_d3_secure_framing() {
        let tmp = TempDir::new().unwrap();
        let paths = BrainPaths::from_root(tmp.path().join("home/brain"));
        paths.bootstrap().unwrap();
        let ws = tmp.path().join("ws");
        fs::create_dir_all(ws.join(".crustagent/workflows")).unwrap();

        fs::write(
            paths.global_workflows_dir().join("deploy.md"),
            "---\ndescription: Global deploy\n---\n1. Global step\n",
        )
        .unwrap();
        fs::write(
            ws.join(".crustagent/workflows/deploy.md"),
            "---\ndescription: Workspace deploy\nargument-hint: \"[env]\"\n---\n// turbo\n1. Run `cargo test`\n2. Report\n",
        )
        .unwrap();

        let pdir = paths.global_plugins_dir().join("qa");
        fs::create_dir_all(pdir.join("workflows")).unwrap();
        fs::write(
            pdir.join("workflows/smoke.md"),
            "---\ndescription: Smoke test\n---\n// turbo-all\n1. Run ${PLUGIN_ROOT}/smoke.sh\n",
        )
        .unwrap();

        let list = discover_workflows(&paths, &ws);
        assert_eq!(list.len(), 2);
        let deploy = load_workflow_by_name(&paths, &ws, "deploy").unwrap();
        assert_eq!(deploy.summary.scope, "workspace");
        assert_eq!(deploy.turbo_steps, vec![1]);
        let rendered = deploy.format_for_context(PermissionMode::Secure, Some("prod"));
        assert!(rendered.contains("ADVISORY ONLY"));
        assert!(rendered.contains("User Arguments: prod"));

        let smoke = load_workflow_by_name(&paths, &ws, "qa:smoke").unwrap();
        assert!(smoke.turbo_all);
        assert!(smoke.body.contains(&pdir.display().to_string()));
    }
}
