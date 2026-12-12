use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::brain::plugins::{discover_plugins, safe_plugin_subpath, substitute_plugin_vars};
use crate::brain::BrainPaths;
use crate::error::{CoreError, CoreResult};

const MAX_RULE_FILE_BYTES: usize = 24_000;
const MAX_RULES_CHAR_BUDGET: usize = 64_000; // ~16k tokens

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadedRule {
    pub scope: String,       // "global" | "workspace" | "global_plugin" | "workspace_plugin"
    pub priority: u8,        // higher wins on conflict
    pub source_kind: String, // "CRUSTAGENT.md" | "AGENTS.md" | "rule"
    pub path: String,
    pub trigger: String,
    #[serde(default)]
    pub globs: Vec<String>,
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

pub fn load_customizations(paths: &BrainPaths, workspace_root: &Path) -> CustomizationBundle {
    let mut rules = Vec::new();
    let mut seen_paths = HashSet::new();
    let plugins = discover_plugins(paths, workspace_root);
    let home = paths.crustagent_home();

    let ws_crust_dir = workspace_root.join(".crustagent");
    for p in plugins.iter().filter(|p| p.enabled && p.scope == "global") {
        let (r, d) = (PathBuf::from(&p.root_path), PathBuf::from(&p.data_path));
        collect_modular_rules(&r.join("rules"), "global_plugin", 1, workspace_root, &home, Some((&r, &d)), &mut seen_paths, &mut rules);
    }
    try_push_standalone_rule(&paths.global_agents_md(), "global", 2, "AGENTS.md", workspace_root, &home, &mut seen_paths, &mut rules);
    try_push_standalone_rule(&paths.global_crustagent_md(), "global", 3, "CRUSTAGENT.md", workspace_root, &home, &mut seen_paths, &mut rules);
    collect_modular_rules(&paths.global_rules_dir(), "global", 3, workspace_root, &home, None, &mut seen_paths, &mut rules);
    for p in plugins.iter().filter(|p| p.enabled && p.scope == "workspace") {
        let (r, d) = (PathBuf::from(&p.root_path), PathBuf::from(&p.data_path));
        collect_modular_rules(&r.join("rules"), "workspace_plugin", 4, workspace_root, &home, Some((&r, &d)), &mut seen_paths, &mut rules);
    }
    let ws_agents = ws_crust_dir.join("AGENTS.md");
    let agents_src = if ws_agents.exists() { ws_agents } else { workspace_root.join("AGENTS.md") };
    try_push_standalone_rule(&agents_src, "workspace", 5, "AGENTS.md", workspace_root, &home, &mut seen_paths, &mut rules);

    let ws_crust = ws_crust_dir.join("CRUSTAGENT.md");
    let crust_src = if ws_crust.exists() { ws_crust } else { workspace_root.join("CRUSTAGENT.md") };
    try_push_standalone_rule(&crust_src, "workspace", 6, "CRUSTAGENT.md", workspace_root, &home, &mut seen_paths, &mut rules);
    collect_modular_rules(
        &ws_crust_dir.join("rules"), "workspace", 6, workspace_root, &home, None, &mut seen_paths, &mut rules,
    );

    enforce_rules_budget(&mut rules);
    let skills = discover_skills(paths, workspace_root);
    CustomizationBundle { rules, skills }
}

pub fn discover_skills(paths: &BrainPaths, workspace_root: &Path) -> Vec<SkillSummary> {
    let mut by_name: HashMap<String, SkillSummary> = HashMap::new();
    let plugins = discover_plugins(paths, workspace_root);

    for p in plugins.iter().filter(|p| p.enabled && p.scope == "global") {
        let root = PathBuf::from(&p.root_path);
        collect_skills_dir(&root.join("skills"), "plugin", Some(&root), &mut by_name);
    }
    collect_skills_dir(&paths.global_skills_dir(), "global", None, &mut by_name);

    let ws_crust = workspace_root.join(".crustagent");
    for p in plugins.iter().filter(|p| p.enabled && p.scope == "workspace") {
        let root = PathBuf::from(&p.root_path);
        collect_skills_dir(&root.join("skills"), "plugin", Some(&root), &mut by_name);
    }
    collect_skills_dir(&ws_crust.join("skills"), "workspace", None, &mut by_name);

    let mut list: Vec<SkillSummary> = by_name.into_values().collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

pub fn load_skill_by_name(paths: &BrainPaths, workspace_root: &Path, skill_name: &str) -> CoreResult<LoadedSkill> {
    let target = skill_name.trim().trim_start_matches('/').to_ascii_lowercase();
    let summary = discover_skills(paths, workspace_root)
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

pub fn match_glob_rules(rules: &[LoadedRule], active_paths: &[String], workspace_root: &Path) -> Vec<LoadedRule> {
    if active_paths.is_empty() {
        return Vec::new();
    }
    let normalized: Vec<String> = active_paths
        .iter()
        .map(|p| {
            let pb = Path::new(p);
            pb.strip_prefix(workspace_root)
                .unwrap_or(pb)
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();

    rules
        .iter()
        .filter(|r| r.trigger == "glob" && !r.globs.is_empty())
        .filter(|r| {
            normalized.iter().any(|cand| {
                let file_name = Path::new(cand).file_name().and_then(|n| n.to_str()).unwrap_or("");
                r.globs.iter().any(|pat| {
                    let pat_norm = pat.trim().replace('\\', "/");
                    glob_match(&pat_norm, cand) || (!pat_norm.contains('/') && glob_match(&pat_norm, file_name))
                })
            })
        })
        .cloned()
        .map(|mut r| {
            r.demoted_to_pointer = false;
            r
        })
        .collect()
}

pub fn extract_manual_rule_mentions(input: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut seen = HashSet::new();
    for token in input.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| matches!(c, ',' | '.' | ';' | ':' | ')' | '(' | '"' | '\''));
        if let Some(name) = cleaned.strip_prefix("@rule:") {
            let key = name.trim().trim_end_matches(".md").to_ascii_lowercase();
            if !key.is_empty() && seen.insert(key.clone()) {
                names.push(key);
            }
        }
    }
    names
}

pub fn load_manual_rule(paths: &BrainPaths, workspace_root: &Path, rule_name: &str) -> Option<LoadedRule> {
    let target = rule_name.trim().trim_start_matches("@rule:").trim_end_matches(".md").to_ascii_lowercase();
    if target.is_empty() { return None; }
    let home = paths.crustagent_home();
    let mut dirs: Vec<(PathBuf, &str, u8, Option<(PathBuf, PathBuf)>)> = vec![
        (workspace_root.join(".crustagent/rules"), "workspace", 6, None),
        (paths.global_rules_dir(), "global", 3, None),
    ];
    for p in discover_plugins(paths, workspace_root).into_iter().filter(|p| p.enabled) {
        let (sc, prio) = if p.scope == "workspace" { ("workspace_plugin", 4) } else { ("global_plugin", 1) };
        dirs.push((PathBuf::from(&p.root_path).join("rules"), sc, prio, Some((PathBuf::from(&p.root_path), PathBuf::from(&p.data_path)))));
    }
    for (dir, scope, priority, pctx) in dirs {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for p in entries.flatten().map(|e| e.path()).filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md")) {
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
            if stem != target { continue; }
            let ctx_ref = pctx.as_ref().map(|(r, d)| (r.as_path(), d.as_path()));
            if let Some(rule) = parse_modular_rule(&p, scope, priority, workspace_root, &home, ctx_ref, true) {
                return Some(rule);
            }
        }
    }
    None
}

pub fn expand_rule_includes(content: &str, rule_dir: &Path, workspace_root: &Path, crustagent_home: &Path) -> String {
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    let canon_ws = fs::canonicalize(workspace_root).ok();
    let canon_home = fs::canonicalize(crustagent_home).ok();

    while let Some(start) = rest.find("@[") {
        out.push_str(&rest[..start]);
        let after_bracket = &rest[start + 2..];
        let Some(mid) = after_bracket.find("](") else {
            out.push_str("@[");
            rest = after_bracket;
            continue;
        };
        let label = &after_bracket[..mid];
        let after_paren = &after_bracket[mid + 2..];
        let Some(end) = after_paren.find(')') else {
            out.push_str(&rest[start..start + 2 + mid + 2]);
            rest = after_paren;
            continue;
        };
        let inc_path = after_paren[..end].trim();
        rest = &after_paren[end + 1..];

        let candidate = resolve_include_candidate(inc_path, rule_dir, workspace_root, crustagent_home);
        let allowed = candidate.and_then(|c| fs::canonicalize(c).ok()).filter(|canon| {
            let name = canon.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if matches!(name, "vault.enc" | ".vault.key") {
                return false;
            }
            canon.is_file()
                && (canon_ws.as_ref().map(|w| canon.starts_with(w)).unwrap_or(false)
                    || canon_home.as_ref().map(|h| canon.starts_with(h)).unwrap_or(false))
        });

        match allowed.and_then(|p| fs::read_to_string(p).ok()) {
            Some(txt) => {
                out.push_str(&format!("\n<!-- include:{label} -->\n{}\n<!-- /include:{label} -->\n", txt.trim()));
            }
            None => {
                out.push_str(&format!("[Include '{label}' blocked: outside workspace/home boundary]"));
            }
        }
    }
    out.push_str(rest);
    out
}

fn resolve_include_candidate(raw: &str, rule_dir: &Path, ws_root: &Path, home: &Path) -> Option<PathBuf> {
    if let Some(sub) = raw.strip_prefix("~/.crustagent/") {
        return Some(home.join(sub));
    }
    let p = Path::new(raw);
    if p.is_absolute() {
        return Some(p.to_path_buf());
    }
    let rel_rule = rule_dir.join(p);
    if rel_rule.exists() { Some(rel_rule) } else { Some(ws_root.join(p)) }
}

fn try_push_standalone_rule(
    path: &Path,
    scope: &str,
    priority: u8,
    source_kind: &str,
    workspace_root: &Path,
    home: &Path,
    seen: &mut HashSet<PathBuf>,
    out: &mut Vec<LoadedRule>,
) {
    let Ok(canon) = fs::canonicalize(path) else { return };
    if !canon.is_file() || !seen.insert(canon.clone()) { return; }
    let Ok(raw) = fs::read_to_string(&canon) else { return };
    let parent = canon.parent().unwrap_or(workspace_root);
    let expanded = expand_rule_includes(&raw, parent, workspace_root, home);
    let clipped = clip_utf8_bytes(&expanded, MAX_RULE_FILE_BYTES);
    if clipped.trim().is_empty() { return; }
    out.push(LoadedRule {
        scope: scope.into(), priority, source_kind: source_kind.into(), path: canon.display().to_string(),
        trigger: "always_on".into(), globs: Vec::new(), description: None, content: clipped, demoted_to_pointer: false,
    });
}

#[allow(clippy::too_many_arguments)]
fn collect_modular_rules(
    dir: &Path, scope: &str, priority: u8, workspace_root: &Path, home: &Path,
    plugin_ctx: Option<(&Path, &Path)>, seen: &mut HashSet<PathBuf>, out: &mut Vec<LoadedRule>,
) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md")).collect();
    paths.sort();
    for path in paths {
        if let Some(rule) = parse_modular_rule(&path, scope, priority, workspace_root, home, plugin_ctx, false) {
            if seen.insert(PathBuf::from(&rule.path)) { out.push(rule); }
        }
    }
}

fn parse_modular_rule(
    path: &Path, scope: &str, priority: u8, workspace_root: &Path, home: &Path,
    plugin_ctx: Option<(&Path, &Path)>, allow_manual: bool,
) -> Option<LoadedRule> {
    let canon = match plugin_ctx {
        Some((proot, _)) => safe_plugin_subpath(proot, path)?,
        None => fs::canonicalize(path).ok()?,
    };
    if !canon.is_file() { return None; }
    let raw = fs::read_to_string(&canon).ok()?;
    let (fm, body) = split_frontmatter(&raw);
    let trigger = fm.and_then(|f| fm_value(f, "trigger")).unwrap_or_else(|| if allow_manual { "manual".into() } else { String::new() });
    if !matches!(trigger.as_str(), "always_on" | "model_decision" | "glob" | "manual") || (!allow_manual && trigger == "manual") {
        return None;
    }
    let globs = fm.and_then(|f| fm_value(f, "globs"))
        .map(|g| g.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    let mut expanded = expand_rule_includes(body, canon.parent().unwrap_or(workspace_root), workspace_root, home);
    if let Some((proot, pdata)) = plugin_ctx { expanded = substitute_plugin_vars(&expanded, proot, pdata); }
    Some(LoadedRule {
        scope: scope.into(), priority, source_kind: "rule".into(), path: canon.display().to_string(),
        trigger, globs, description: fm.and_then(|f| fm_value(f, "description")),
        content: clip_utf8_bytes(&expanded, MAX_RULE_FILE_BYTES), demoted_to_pointer: false,
    })
}

fn collect_skills_dir(skills_dir: &Path, scope: &str, plugin_root: Option<&Path>, by_name: &mut HashMap<String, SkillSummary>) {
    let Ok(entries) = fs::read_dir(skills_dir) else { return };
    let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dirs.sort();

    for dir in dirs {
        let skill_md = dir.join("SKILL.md");
        let canon = if let Some(proot) = plugin_root {
            let Some(c) = safe_plugin_subpath(proot, &skill_md) else { continue };
            c
        } else {
            let Ok(c) = fs::canonicalize(&skill_md) else { continue };
            c
        };
        let Ok(raw) = fs::read_to_string(&canon) else { continue };
        let (fm, _) = split_frontmatter(&raw);
        let folder_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("skill").to_string();
        let name = fm.and_then(|t| fm_value(t, "name")).unwrap_or(folder_name);
        let description = fm.and_then(|t| fm_value(t, "description")).unwrap_or_else(|| "Custom CrustAgent skill".to_string());
        let argument_hint = fm.and_then(|t| fm_value(t, "argument-hint"));
        let disable_model_invocation = fm
            .and_then(|t| fm_value(t, "disable-model-invocation"))
            .map(|v| v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);

        by_name.insert(name.to_ascii_lowercase(), SkillSummary {
            name, scope: scope.to_string(), description, argument_hint, disable_model_invocation, path: canon.display().to_string(),
        });
    }
}

fn enforce_rules_budget(rules: &mut [LoadedRule]) {
    let mut used = 0usize;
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

pub(crate) fn split_frontmatter(raw: &str) -> (Option<&str>, &str) {
    let trimmed = raw.trim_start_matches('\u{feff}');
    if let Some(after_open) = trimmed.strip_prefix("---\n").or_else(|| trimmed.strip_prefix("---\r\n")) {
        if let Some(end_pos) = after_open.find("\n---") {
            let fm = &after_open[..end_pos];
            let rest = &after_open[end_pos + 4..];
            let rest = rest.strip_prefix('\r').unwrap_or(rest).strip_prefix('\n').unwrap_or(rest);
            return (Some(fm), rest);
        }
    }
    (None, raw)
}

pub(crate) fn fm_value(fm: &str, key: &str) -> Option<String> {
    let prefix = format!("{key}:");
    for line in fm.lines() {
        if let Some(val) = line.trim().strip_prefix(&prefix) {
            let v = val.trim().trim_matches('"').trim_matches('\'').trim();
            if !v.is_empty() { return Some(v.to_string()); }
        }
    }
    None
}

fn clip_utf8_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    format!("{}\n\n[Rule truncated at 24 KB limit]", &s[..end])
}

fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    glob_match_chars(&p, &t)
}

fn glob_match_chars(p: &[char], t: &[char]) -> bool {
    if p.is_empty() { return t.is_empty(); }
    if p[0] == '*' {
        let mut idx = 0;
        while idx < p.len() && p[idx] == '*' { idx += 1; }
        let rest_p = &p[idx..];
        let is_double = idx >= 2;
        for i in 0..=t.len() {
            if !is_double && i > 0 && t[i - 1] == '/' { break; }
            if glob_match_chars(rest_p, &t[i..]) { return true; }
        }
        return false;
    }
    if t.is_empty() { return false; }
    if p[0] == '?' || p[0] == t[0] { return glob_match_chars(&p[1..], &t[1..]); }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn glob_manual_and_boundary_checked_includes_work() {
        let tmp = TempDir::new().unwrap();
        let paths = BrainPaths::from_root(tmp.path().join("home/brain"));
        paths.bootstrap().unwrap();
        let ws = tmp.path().join("ws");
        fs::create_dir_all(ws.join(".crustagent/rules")).unwrap();
        fs::create_dir_all(ws.join("src")).unwrap();
        fs::write(ws.join("src/lib.rs"), "pub fn ok() {}").unwrap();
        let outside = tmp.path().join("outside.txt");
        fs::write(&outside, "secret").unwrap();

        fs::write(ws.join(".crustagent/rules/rust.md"), "---\ntrigger: glob\nglobs: \"*.rs, Cargo.toml\"\n---\nUse Result.").unwrap();
        fs::write(ws.join(".crustagent/rules/manual_sec.md"), &format!("---\ntrigger: manual\n---\n@[lib](src/lib.rs)\n@[bad]({})", outside.display())).unwrap();

        let bundle = load_customizations(&paths, &ws);
        let matched = match_glob_rules(&bundle.rules, &[ws.join("src/lib.rs").display().to_string()], &ws);
        assert_eq!(matched.len(), 1);
        assert!(!matched[0].demoted_to_pointer);

        let mentions = extract_manual_rule_mentions("Please check @rule:manual_sec before editing");
        assert_eq!(mentions, vec!["manual_sec"]);
        let loaded = load_manual_rule(&paths, &ws, &mentions[0]).unwrap();
        assert!(loaded.content.contains("pub fn ok()"));
        assert!(loaded.content.contains("blocked: outside workspace/home boundary"));
    }
}
