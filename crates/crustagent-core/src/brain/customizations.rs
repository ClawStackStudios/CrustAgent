use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};

const MAX_RULE_FILE_BYTES: usize = 24_000;
const MAX_RULES_CHAR_BUDGET: usize = 64_000; // ~16k tokens

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadedRule {
    pub scope: String,     // "global" | "workspace" | "plugin"
    pub priority: u8,      // higher wins on conflict
    pub source_kind: String, // "CRUSTAGENT.md" | "AGENTS.md" | "rule"
    pub path: String,
    pub trigger: String,
    pub description: Option<String>,
    pub content: String,
    pub demoted_to_pointer: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillSummary {
    pub name: String,
    pub scope: String, // "global" | "workspace" | "plugin"
    pub description: String,
    pub argument_hint: Option<String>,
    pub disable_model_invocation: bool,
    pub path: String,
}

#[derive(Debug, Clone)]
pub struct LoadedSkill {
    pub summary: SkillSummary,
    pub body: String,
}

#[derive(Debug, Clone, Default)]
pub struct CustomizationBundle {
    pub rules: Vec<LoadedRule>,
    pub skills: Vec<SkillSummary>,
}

#[derive(Debug, Deserialize)]
struct PluginManifest {
    #[serde(default = "default_true")]
    enabled: bool,
}

fn default_true() -> bool {
    true
}

pub fn load_customizations(paths: &BrainPaths, workspace_root: &Path) -> CustomizationBundle {
    let mut rules = Vec::new();
    let mut seen_paths = HashSet::new();

    // Priority 1: Global plugins
    collect_plugin_rules(
        &paths.global_plugins_dir(),
        "global_plugin",
        1,
        &mut seen_paths,
        &mut rules,
    );
    // Priority 2: Global AGENTS.md (portable fallback)
    try_push_standalone_rule(
        &paths.global_agents_md(),
        "global",
        2,
        "AGENTS.md",
        &mut seen_paths,
        &mut rules,
    );
    // Priority 3: Global CRUSTAGENT.md + ~/.crustagent/rules/*.md
    try_push_standalone_rule(
        &paths.global_crustagent_md(),
        "global",
        3,
        "CRUSTAGENT.md",
        &mut seen_paths,
        &mut rules,
    );
    collect_modular_rules(
        &paths.global_rules_dir(),
        "global",
        3,
        &mut seen_paths,
        &mut rules,
    );

    let ws_crust_dir = workspace_root.join(".crustagent");
    // Priority 4: Workspace plugins
    collect_plugin_rules(
        &ws_crust_dir.join("plugins"),
        "workspace_plugin",
        4,
        &mut seen_paths,
        &mut rules,
    );
    // Priority 5: Workspace AGENTS.md (.crustagent/AGENTS.md, or repo-root AGENTS.md fallback)
    let ws_agents = ws_crust_dir.join("AGENTS.md");
    if ws_agents.exists() {
        try_push_standalone_rule(&ws_agents, "workspace", 5, "AGENTS.md", &mut seen_paths, &mut rules);
    } else {
        try_push_standalone_rule(
            &workspace_root.join("AGENTS.md"),
            "workspace",
            5,
            "AGENTS.md",
            &mut seen_paths,
            &mut rules,
        );
    }
    // Priority 6 (Highest): Workspace CRUSTAGENT.md + <workspace>/.crustagent/rules/*.md
    let ws_crust = ws_crust_dir.join("CRUSTAGENT.md");
    if ws_crust.exists() {
        try_push_standalone_rule(
            &ws_crust,
            "workspace",
            6,
            "CRUSTAGENT.md",
            &mut seen_paths,
            &mut rules,
        );
    } else {
        try_push_standalone_rule(
            &workspace_root.join("CRUSTAGENT.md"),
            "workspace",
            6,
            "CRUSTAGENT.md",
            &mut seen_paths,
            &mut rules,
        );
    }
    collect_modular_rules(
        &ws_crust_dir.join("rules"),
        "workspace",
        6,
        &mut seen_paths,
        &mut rules,
    );

    enforce_rules_budget(&mut rules);
    let skills = discover_skills(paths, workspace_root);
    CustomizationBundle { rules, skills }
}

pub fn discover_skills(paths: &BrainPaths, workspace_root: &Path) -> Vec<SkillSummary> {
    let mut by_name: HashMap<String, SkillSummary> = HashMap::new();

    // Lowest to highest precedence so higher scope cleanly overrides same-named skills
    collect_plugin_skills(&paths.global_plugins_dir(), "plugin", &mut by_name);
    collect_skills_dir(&paths.global_skills_dir(), "global", &mut by_name);

    let ws_crust = workspace_root.join(".crustagent");
    collect_plugin_skills(&ws_crust.join("plugins"), "plugin", &mut by_name);
    collect_skills_dir(&ws_crust.join("skills"), "workspace", &mut by_name);

    let mut list: Vec<SkillSummary> = by_name.into_values().collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

pub fn load_skill_by_name(
    paths: &BrainPaths,
    workspace_root: &Path,
    skill_name: &str,
) -> CoreResult<LoadedSkill> {
    let target = skill_name.trim().trim_start_matches('/').to_ascii_lowercase();
    let skills = discover_skills(paths, workspace_root);
    let summary = skills
        .into_iter()
        .find(|s| s.name.to_ascii_lowercase() == target)
        .ok_or_else(|| CoreError::NotFound(format!("skill '{skill_name}'")))?;

    let raw = fs::read_to_string(&summary.path)?;
    let (_, body) = split_frontmatter(&raw);
    Ok(LoadedSkill {
        summary,
        body: body.trim().to_string(),
    })
}

fn try_push_standalone_rule(
    path: &Path,
    scope: &str,
    priority: u8,
    source_kind: &str,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<LoadedRule>,
) {
    let Ok(canon) = fs::canonicalize(path) else {
        return;
    };
    if !canon.is_file() || !seen.insert(canon.clone()) {
        return;
    }
    let Ok(raw) = fs::read_to_string(&canon) else {
        return;
    };
    let clipped = clip_utf8_bytes(&raw, MAX_RULE_FILE_BYTES);
    if clipped.trim().is_empty() {
        return;
    }
    out.push(LoadedRule {
        scope: scope.to_string(),
        priority,
        source_kind: source_kind.to_string(),
        path: canon.display().to_string(),
        trigger: "always_on".to_string(),
        description: None,
        content: clipped,
        demoted_to_pointer: false,
    });
}

fn collect_modular_rules(
    dir: &Path,
    scope: &str,
    priority: u8,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<LoadedRule>,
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
        let Ok(canon) = fs::canonicalize(&path) else {
            continue;
        };
        if !canon.is_file() || !seen.insert(canon.clone()) {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&canon) else {
            continue;
        };
        let (fm, body) = split_frontmatter(&raw);
        let Some(fm_text) = fm else {
            continue;
        };
        let trigger = fm_value(fm_text, "trigger").unwrap_or_default();
        if !matches!(
            trigger.as_str(),
            "always_on" | "model_decision" | "glob" | "manual"
        ) {
            continue;
        }
        if trigger == "manual" {
            continue;
        }
        let description = fm_value(fm_text, "description");
        let clipped = clip_utf8_bytes(body, MAX_RULE_FILE_BYTES);
        out.push(LoadedRule {
            scope: scope.to_string(),
            priority,
            source_kind: "rule".to_string(),
            path: canon.display().to_string(),
            trigger,
            description,
            content: clipped,
            demoted_to_pointer: false,
        });
    }
}

fn collect_plugin_rules(
    plugins_dir: &Path,
    scope: &str,
    priority: u8,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<LoadedRule>,
) {
    for pdir in enabled_plugin_dirs(plugins_dir) {
        collect_modular_rules(&pdir.join("rules"), scope, priority, seen, out);
    }
}

fn collect_plugin_skills(
    plugins_dir: &Path,
    scope: &str,
    by_name: &mut HashMap<String, SkillSummary>,
) {
    for pdir in enabled_plugin_dirs(plugins_dir) {
        collect_skills_dir(&pdir.join("skills"), scope, by_name);
    }
}

fn enabled_plugin_dirs(plugins_dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(plugins_dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .filter(|p| {
            let manifest = p.join("plugin.json");
            if let Ok(raw) = fs::read_to_string(manifest) {
                serde_json::from_str::<PluginManifest>(&raw)
                    .map(|m| m.enabled)
                    .unwrap_or(true)
            } else {
                true
            }
        })
        .collect();
    dirs.sort();
    dirs
}

fn collect_skills_dir(
    skills_dir: &Path,
    scope: &str,
    by_name: &mut HashMap<String, SkillSummary>,
) {
    let Ok(entries) = fs::read_dir(skills_dir) else {
        return;
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();

    for dir in dirs {
        let skill_md = dir.join("SKILL.md");
        let Ok(canon) = fs::canonicalize(&skill_md) else {
            continue;
        };
        let Ok(raw) = fs::read_to_string(&canon) else {
            continue;
        };
        let (fm, _) = split_frontmatter(&raw);
        let folder_name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("skill")
            .to_string();
        let name = fm
            .and_then(|t| fm_value(t, "name"))
            .unwrap_or(folder_name);
        let description = fm
            .and_then(|t| fm_value(t, "description"))
            .unwrap_or_else(|| "Custom CrustAgent skill".to_string());
        let argument_hint = fm.and_then(|t| fm_value(t, "argument-hint"));
        let disable_model_invocation = fm
            .and_then(|t| fm_value(t, "disable-model-invocation"))
            .map(|v| v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        by_name.insert(
            name.to_ascii_lowercase(),
            SkillSummary {
                name,
                scope: scope.to_string(),
                description,
                argument_hint,
                disable_model_invocation,
                path: canon.display().to_string(),
            },
        );
    }
}

fn enforce_rules_budget(rules: &mut [LoadedRule]) {
    let mut used = 0usize;
    // Keep highest-priority rules inline first
    let mut indices: Vec<usize> = (0..rules.len()).collect();
    indices.sort_by(|&a, &b| rules[b].priority.cmp(&rules[a].priority));
    for idx in indices {
        if rules[idx].trigger != "always_on" {
            rules[idx].demoted_to_pointer = true;
            continue;
        }
        let len = rules[idx].content.len();
        if used + len > MAX_RULES_CHAR_BUDGET && used > 0 {
            rules[idx].demoted_to_pointer = true;
        } else {
            used += len;
        }
    }
}

fn split_frontmatter(raw: &str) -> (Option<&str>, &str) {
    let trimmed = raw.trim_start_matches('\u{feff}');
    if let Some(after_open) = trimmed.strip_prefix("---\n").or_else(|| trimmed.strip_prefix("---\r\n")) {
        if let Some(end_pos) = after_open.find("\n---") {
            let fm = &after_open[..end_pos];
            let rest = &after_open[end_pos + 4..];
            let rest = rest.strip_prefix('\r').unwrap_or(rest);
            let rest = rest.strip_prefix('\n').unwrap_or(rest);
            return (Some(fm), rest);
        }
    }
    (None, raw)
}

fn fm_value(fm: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    for line in fm.lines() {
        let trimmed = line.trim();
        if let Some(val) = trimmed.strip_prefix(&prefix) {
            let v = val.trim().trim_matches('"').trim_matches('\'').trim();
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn clip_utf8_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}\n\n[Rule truncated at 24 KB limit]", &s[..end])
}
