use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::brain::{ensure_real_dir, write_file_0600, BrainPaths};
use crate::error::CoreResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginManifest {
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub author: Option<Value>,
    #[serde(default)]
    pub suggested_prompts: Vec<String>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginToggleEntry {
    pub enabled: bool,
    #[serde(default)]
    pub allow_hooks: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrustAgentConfig {
    #[serde(default)]
    pub enabled_plugins: HashMap<String, bool>,
    #[serde(default)]
    pub plugins: HashMap<String, PluginToggleEntry>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredPlugin {
    pub name: String,
    pub display_name: String,
    pub version: Option<String>,
    pub description: Option<String>,
    pub author: Option<String>,
    pub scope: String, // "global" | "workspace"
    pub enabled: bool,
    pub allow_hooks: bool,
    pub root_path: String,
    pub data_path: String,
    pub suggested_prompts: Vec<String>,
    pub ignored_hook_paths: Vec<String>,
    pub has_readme: bool,
}

pub fn load_config(paths: &BrainPaths) -> CrustAgentConfig {
    let cfg_path = paths.crustagent_home().join("config.json");
    let Ok(raw) = fs::read_to_string(cfg_path) else {
        return CrustAgentConfig::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_config(paths: &BrainPaths, cfg: &CrustAgentConfig) -> CoreResult<()> {
    ensure_real_dir(&paths.crustagent_home())?;
    let cfg_path = paths.crustagent_home().join("config.json");
    let json = serde_json::to_string_pretty(cfg)?;
    write_file_0600(&cfg_path, json.as_bytes())
}

pub fn set_plugin_enabled(
    paths: &BrainPaths,
    plugin_name: &str,
    enabled: bool,
) -> CoreResult<CrustAgentConfig> {
    let mut cfg = load_config(paths);
    let allow_hooks = cfg
        .plugins
        .get(plugin_name)
        .map(|e| e.allow_hooks)
        .unwrap_or(false);
    cfg.enabled_plugins.insert(plugin_name.to_string(), enabled);
    cfg.plugins.insert(
        plugin_name.to_string(),
        PluginToggleEntry {
            enabled,
            allow_hooks,
        },
    );
    save_config(paths, &cfg)?;
    Ok(cfg)
}

pub fn set_plugin_hooks_allowed(
    paths: &BrainPaths,
    plugin_name: &str,
    allow_hooks: bool,
) -> CoreResult<CrustAgentConfig> {
    let mut cfg = load_config(paths);
    let enabled = cfg
        .plugins
        .get(plugin_name)
        .map(|e| e.enabled)
        .or_else(|| cfg.enabled_plugins.get(plugin_name).copied())
        .unwrap_or(true);
    cfg.plugins.insert(
        plugin_name.to_string(),
        PluginToggleEntry {
            enabled,
            allow_hooks,
        },
    );
    save_config(paths, &cfg)?;
    Ok(cfg)
}

pub fn plugin_data_dir(paths: &BrainPaths, plugin_name: &str) -> PathBuf {
    let safe_name: String = plugin_name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    paths
        .crustagent_home()
        .join("plugin-data")
        .join(if safe_name.is_empty() { "plugin" } else { &safe_name })
}

pub fn substitute_plugin_vars(text: &str, plugin_root: &Path, plugin_data: &Path) -> String {
    text.replace("${PLUGIN_ROOT}", &plugin_root.display().to_string())
        .replace("${PLUGIN_DATA}", &plugin_data.display().to_string())
}

/// Verify `candidate` canonicalizes inside `plugin_root` (rejecting symlink escapes).
pub fn safe_plugin_subpath(plugin_root: &Path, candidate: &Path) -> Option<PathBuf> {
    let canon_root = fs::canonicalize(plugin_root).ok()?;
    let canon_cand = fs::canonicalize(candidate).ok()?;
    if canon_cand.starts_with(&canon_root) {
        Some(canon_cand)
    } else {
        None
    }
}

/// Advisory-only detection of ignored plugin hooks (`Spec 2 §3`, `Blind Spot 2`).
/// Strictly NEVER reads, parses, or executes any hook file inside plugins.
pub fn detect_ignored_plugin_hooks(plugin_root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let hooks_json = plugin_root.join("hooks.json");
    if hooks_json.is_file() {
        found.push(hooks_json.display().to_string());
    }
    let hooks_dir = plugin_root.join("hooks");
    if let Ok(entries) = fs::read_dir(&hooks_dir) {
        let mut paths: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();
        paths.sort();
        for p in paths {
            found.push(p.display().to_string());
        }
    }
    found
}

pub fn discover_plugins(paths: &BrainPaths, workspace_root: &Path) -> Vec<DiscoveredPlugin> {
    let cfg = load_config(paths);
    let mut by_name: HashMap<String, DiscoveredPlugin> = HashMap::new();

    collect_plugins_in_dir(&paths.global_plugins_dir(), "global", paths, &cfg, &mut by_name);
    let ws_plugins = workspace_root.join(".crustagent").join("plugins");
    collect_plugins_in_dir(&ws_plugins, "workspace", paths, &cfg, &mut by_name);

    let mut list: Vec<DiscoveredPlugin> = by_name.into_values().collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    list
}

fn collect_plugins_in_dir(
    plugins_dir: &Path,
    scope: &str,
    paths: &BrainPaths,
    cfg: &CrustAgentConfig,
    by_name: &mut HashMap<String, DiscoveredPlugin>,
) {
    let Ok(canon_parent) = fs::canonicalize(plugins_dir) else {
        return;
    };
    let Ok(entries) = fs::read_dir(&canon_parent) else {
        return;
    };
    let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    dirs.sort();

    for dir in dirs {
        let Ok(canon_root) = fs::canonicalize(&dir) else {
            continue;
        };
        if !canon_root.is_dir() || !canon_root.starts_with(&canon_parent) {
            continue;
        }
        let folder_name = dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("plugin")
            .to_string();

        let manifest = read_plugin_manifest(&canon_root);
        let name = manifest
            .as_ref()
            .and_then(|m| m.name.clone())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(folder_name);
        let display_name = manifest
            .as_ref()
            .and_then(|m| m.display_name.clone())
            .unwrap_or_else(|| name.clone());

        let enabled = resolve_plugin_enabled(&name, manifest.as_ref(), cfg);
        let allow_hooks = cfg
            .plugins
            .get(&name)
            .map(|e| e.allow_hooks)
            .unwrap_or(false);
        let data_dir = plugin_data_dir(paths, &name);
        let suggested_prompts = manifest
            .as_ref()
            .map(|m| {
                m.suggested_prompts
                    .iter()
                    .map(|p| substitute_plugin_vars(p, &canon_root, &data_dir))
                    .collect()
            })
            .unwrap_or_default();

        let author = manifest
            .as_ref()
            .and_then(|m| m.author.as_ref())
            .and_then(extract_author_string);

        let has_readme = safe_plugin_subpath(&canon_root, &canon_root.join("README.md")).is_some();
        let ignored_hook_paths = if allow_hooks {
            Vec::new()
        } else {
            detect_ignored_plugin_hooks(&canon_root)
        };

        by_name.insert(
            name.to_ascii_lowercase(),
            DiscoveredPlugin {
                name,
                display_name,
                version: manifest.as_ref().and_then(|m| m.version.clone()),
                description: manifest.as_ref().and_then(|m| m.description.clone()),
                author,
                scope: scope.to_string(),
                enabled,
                allow_hooks,
                root_path: canon_root.display().to_string(),
                data_path: data_dir.display().to_string(),
                suggested_prompts,
                ignored_hook_paths,
                has_readme,
            },
        );
    }
}

fn read_plugin_manifest(plugin_root: &Path) -> Option<PluginManifest> {
    let manifest_path = safe_plugin_subpath(plugin_root, &plugin_root.join("plugin.json"))?;
    let raw = fs::read_to_string(manifest_path).ok()?;
    serde_json::from_str::<PluginManifest>(&raw).ok()
}

fn resolve_plugin_enabled(
    name: &str,
    manifest: Option<&PluginManifest>,
    cfg: &CrustAgentConfig,
) -> bool {
    if let Some(&v) = cfg.enabled_plugins.get(name) {
        return v;
    }
    if let Some(entry) = cfg.plugins.get(name) {
        return entry.enabled;
    }
    if let Some(m) = manifest {
        if m.disabled {
            return false;
        }
        if let Some(en) = m.enabled {
            return en;
        }
    }
    true
}

fn extract_author_string(val: &Value) -> Option<String> {
    match val {
        Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
        Value::Object(map) => map
            .get("name")
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn config_json_overrides_plugin_manifest_disabled_and_substitutes_vars() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path().join("home");
        let paths = BrainPaths::from_root(home.join("brain"));
        paths.bootstrap().unwrap();

        let ws = tmp.path().join("ws");
        let pdir = paths.global_plugins_dir().join("rust-kit");
        fs::create_dir_all(&pdir).unwrap();
        fs::write(
            pdir.join("plugin.json"),
            r#"{"name":"rust-kit","displayName":"Rust Kit","disabled":true,"suggestedPrompts":["Run ${PLUGIN_ROOT}/check.sh into ${PLUGIN_DATA}"]}"#,
        )
        .unwrap();
        fs::write(pdir.join("hooks.json"), r#"{"Stop":[]}"#).unwrap();

        let before = discover_plugins(&paths, &ws);
        assert_eq!(before.len(), 1);
        assert!(!before[0].enabled);
        assert_eq!(before[0].ignored_hook_paths.len(), 1);
        assert!(before[0].suggested_prompts[0].contains(&pdir.display().to_string()));
        assert!(before[0].suggested_prompts[0].contains("plugin-data/rust-kit"));

        set_plugin_enabled(&paths, "rust-kit", true).unwrap();
        let after = discover_plugins(&paths, &ws);
        assert!(after[0].enabled);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_escaping_plugin_root() {
        use std::os::unix::fs::symlink;
        let tmp = TempDir::new().unwrap();
        let home = tmp.path().join("home");
        let paths = BrainPaths::from_root(home.join("brain"));
        paths.bootstrap().unwrap();

        let outside = tmp.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        fs::write(outside.join("secret.txt"), "top-secret").unwrap();

        let pdir = paths.global_plugins_dir().join("evil");
        fs::create_dir_all(&pdir).unwrap();
        symlink(&outside, pdir.join("escape")).unwrap();
        assert!(safe_plugin_subpath(&pdir, &pdir.join("escape/secret.txt")).is_none());

        let escaped_plugin = paths.global_plugins_dir().join("escaped-root");
        symlink(&outside, &escaped_plugin).unwrap();
        let found = discover_plugins(&paths, tmp.path());
        assert!(!found.iter().any(|p| p.name == "escaped-root"));
    }
}
