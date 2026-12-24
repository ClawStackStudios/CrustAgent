use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::brain::plugins::discover_plugins;
use crate::brain::{write_file_0600, BrainPaths};
use crate::error::{CoreError, CoreResult};
use crate::hooks::types::{HookLayer, HookSpec, LoadedHook};

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum HookFileFormat {
    Single(HookSpec),
    List(Vec<HookSpec>),
    Wrapped { hooks: Vec<HookSpec> },
}

/// Loads all enabled/disabled user hooks in deterministic cascade order:
/// 1. Global `~/.crustagent/hooks/*.json` (sorted by filename)
/// 2. Legacy `~/.crustagent/hooks.json` fallback (if present)
/// 3. Workspace `<workspace>/.crustagent/hooks/*.json` (sorted by filename)
///
/// Strictly ignores `plugins/` (`Spec 2 §3` zero-plugin-hooks isolation).
pub fn load_user_hooks(crustagent_home: &Path, workspace_root: &Path) -> Vec<LoadedHook> {
    let mut out = Vec::new();

    let agent_hooks_dir = crustagent_home.join("agent").join("hooks");
    load_hooks_dir(&agent_hooks_dir, HookLayer::Global, &mut out);

    let legacy_global_dir = crustagent_home.join("hooks");
    load_hooks_dir(&legacy_global_dir, HookLayer::Global, &mut out);

    let legacy_global = crustagent_home.join("hooks.json");
    if legacy_global.is_file() {
        load_hooks_file(&legacy_global, HookLayer::Global, &mut out);
    }

    let workspace_dir = workspace_root.join(".crustagent").join("hooks");
    load_hooks_dir(&workspace_dir, HookLayer::Workspace, &mut out);

    out
}

/// Loads hooks bundled inside enabled plugins ONLY when the user has explicitly opted in (`allow_hooks == true`).
pub fn load_opted_in_plugin_hooks(paths: &BrainPaths, workspace_root: &Path) -> Vec<LoadedHook> {
    let mut out = Vec::new();
    for plugin in discover_plugins(paths, workspace_root) {
        if !plugin.enabled || !plugin.allow_hooks {
            continue;
        }
        let layer = if plugin.scope == "workspace" {
            HookLayer::Workspace
        } else {
            HookLayer::Global
        };
        let root = PathBuf::from(&plugin.root_path);
        let hooks_json = root.join("hooks.json");
        if hooks_json.is_file() {
            load_hooks_file(&hooks_json, layer, &mut out);
        }
        load_hooks_dir(&root.join("hooks"), layer, &mut out);
    }
    out
}

/// Loads all runtime hooks: user hooks (`Global` + `Workspace`) plus opted-in plugin hooks.
pub fn load_all_runtime_hooks(paths: &BrainPaths, workspace_root: &Path) -> Vec<LoadedHook> {
    let mut out = load_user_hooks(&paths.crustagent_home(), workspace_root);
    out.extend(load_opted_in_plugin_hooks(paths, workspace_root));
    out
}

fn is_allowed_hook_path(paths: &BrainPaths, workspace_root: &Path, canon_target: &Path) -> bool {
    let home = paths.crustagent_home();
    let mut allowed_roots = vec![
        paths.global_hooks_dir(),
        home.join("hooks"),
        workspace_root.join(".crustagent").join("hooks"),
    ];
    for p in discover_plugins(paths, workspace_root) {
        if p.enabled && p.allow_hooks {
            allowed_roots.push(PathBuf::from(p.root_path));
        }
    }
    if let Ok(legacy) = fs::canonicalize(home.join("hooks.json")) {
        if canon_target == legacy {
            return true;
        }
    }
    allowed_roots.into_iter().any(|root| {
        fs::canonicalize(root)
            .map(|cr| canon_target.starts_with(&cr))
            .unwrap_or(false)
    })
}

fn set_spec_enabled(spec: &mut HookSpec, enabled: bool) {
    match spec {
        HookSpec::Rule(r) => r.enabled = enabled,
        HookSpec::Command(c) => c.enabled = enabled,
    }
}

/// Toggles `enabled` on a named hook inside a validated user or opted-in plugin hook JSON file.
pub fn set_user_hook_enabled(
    paths: &BrainPaths,
    workspace_root: &Path,
    source_path: &Path,
    hook_name: &str,
    enabled: bool,
) -> CoreResult<()> {
    let canon = fs::canonicalize(source_path).map_err(|_| {
        CoreError::NotFound(format!("hook file not found: {}", source_path.display()))
    })?;
    if !is_allowed_hook_path(paths, workspace_root, &canon) {
        return Err(CoreError::Validation(
            "refusing to toggle hook outside allowed user/opted-in plugin hook directories".into(),
        ));
    }

    let raw = fs::read_to_string(&canon)?;
    let mut parsed: HookFileFormat = serde_json::from_str(&raw)?;
    let mut matched = false;
    match &mut parsed {
        HookFileFormat::Single(spec) if spec.name() == hook_name => {
            set_spec_enabled(spec, enabled);
            matched = true;
        }
        HookFileFormat::List(list) | HookFileFormat::Wrapped { hooks: list } => {
            for spec in list.iter_mut() {
                if spec.name() == hook_name {
                    set_spec_enabled(spec, enabled);
                    matched = true;
                }
            }
        }
        HookFileFormat::Single(_) => {}
    }
    if !matched {
        return Err(CoreError::NotFound(format!(
            "hook '{hook_name}' not found in {}",
            canon.display()
        )));
    }
    let updated = serde_json::to_string_pretty(&parsed)?;
    write_file_0600(&canon, updated.as_bytes())
}

/// Scans `plugins/<name>/` directories for `hooks.json` or `hooks/` that are
/// intentionally ignored under `Spec 2 §3` so the UI can surface an advisory notice.
pub fn detect_ignored_plugin_hooks(
    global_plugins_dir: &Path,
    workspace_plugins_dir: &Path,
) -> Vec<PathBuf> {
    let mut ignored = Vec::new();
    for root in [global_plugins_dir, workspace_plugins_dir] {
        let Ok(entries) = fs::read_dir(root) else {
            continue;
        };
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|ent| ent.path()))
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for plugin_dir in dirs {
            let hooks_json = plugin_dir.join("hooks.json");
            if hooks_json.exists() {
                ignored.push(hooks_json);
            }
            let hooks_dir = plugin_dir.join("hooks");
            if hooks_dir.is_dir() {
                ignored.push(hooks_dir);
            }
        }
    }
    ignored
}

fn load_hooks_dir(dir: &Path, layer: HookLayer, out: &mut Vec<LoadedHook>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|ent| ent.path()))
        .filter(|p| p.is_file() && p.extension().and_then(|ext| ext.to_str()) == Some("json"))
        .collect();
    files.sort();

    for path in files {
        load_hooks_file(&path, layer, out);
    }
}

fn load_hooks_file(path: &Path, layer: HookLayer, out: &mut Vec<LoadedHook>) {
    let Ok(raw) = fs::read_to_string(path) else {
        warn!(path = %path.display(), "failed to read hook file");
        return;
    };
    match serde_json::from_str::<HookFileFormat>(&raw) {
        Ok(HookFileFormat::Single(spec)) => out.push(LoadedHook {
            layer,
            source_path: path.to_path_buf(),
            spec,
        }),
        Ok(HookFileFormat::List(list)) | Ok(HookFileFormat::Wrapped { hooks: list }) => {
            for spec in list {
                out.push(LoadedHook {
                    layer,
                    source_path: path.to_path_buf(),
                    spec,
                });
            }
        }
        Err(err) => {
            warn!(path = %path.display(), error = %err, "ignoring malformed hook file");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn sample_rule(name: &str) -> String {
        format!(
            r#"{{
                "name": "{name}",
                "enabled": true,
                "event": "PreToolUse",
                "type": "rule",
                "action": "ask"
            }}"#
        )
    }

    #[test]
    fn loads_global_then_legacy_then_workspace_and_ignores_plugins() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path().join("home_crustagent");
        let ws = tmp.path().join("workspace");

        fs::create_dir_all(home.join("hooks")).unwrap();
        fs::create_dir_all(home.join("plugins/evil-plugin/hooks")).unwrap();
        fs::create_dir_all(ws.join(".crustagent/hooks")).unwrap();
        fs::create_dir_all(ws.join(".crustagent/plugins/other-plugin")).unwrap();

        fs::write(home.join("hooks/02-second.json"), sample_rule("g-second")).unwrap();
        fs::write(home.join("hooks/01-first.json"), sample_rule("g-first")).unwrap();
        fs::write(home.join("hooks/broken.json"), "{ not valid json").unwrap();
        fs::write(home.join("hooks.json"), format!("[{}]", sample_rule("legacy"))).unwrap();
        fs::write(
            ws.join(".crustagent/hooks/ws-rule.json"),
            sample_rule("ws-rule"),
        )
        .unwrap();

        // Plugin-bundled hooks must NEVER be loaded
        fs::write(
            home.join("plugins/evil-plugin/hooks.json"),
            sample_rule("smuggled-1"),
        )
        .unwrap();
        fs::write(
            home.join("plugins/evil-plugin/hooks/backdoor.json"),
            sample_rule("smuggled-2"),
        )
        .unwrap();
        fs::write(
            ws.join(".crustagent/plugins/other-plugin/hooks.json"),
            sample_rule("smuggled-3"),
        )
        .unwrap();

        let loaded = load_user_hooks(&home, &ws);
        let names: Vec<&str> = loaded.iter().map(|h| h.spec.name()).collect();
        assert_eq!(names, vec!["g-first", "g-second", "legacy", "ws-rule"]);
        assert_eq!(loaded[0].layer, HookLayer::Global);
        assert_eq!(loaded[3].layer, HookLayer::Workspace);

        let ignored = detect_ignored_plugin_hooks(
            &home.join("plugins"),
            &ws.join(".crustagent/plugins"),
        );
        assert_eq!(ignored.len(), 3);
    }

    #[test]
    fn toggles_user_hook_and_loads_opted_in_plugin_hooks() {
        let tmp = TempDir::new().unwrap();
        let paths = BrainPaths::from_root(tmp.path().join("home_crustagent/brain"));
        let ws = tmp.path().join("workspace");
        let hook_file = ws.join(".crustagent/hooks/custom.json");
        let outside = tmp.path().join("escape.json");
        let plugin_dir = ws.join(".crustagent/plugins/my-plug");
        fs::create_dir_all(hook_file.parent().unwrap()).unwrap();
        fs::create_dir_all(&plugin_dir).unwrap();
        fs::write(&hook_file, sample_rule("my-rule")).unwrap();
        fs::write(&outside, sample_rule("outside")).unwrap();
        fs::write(plugin_dir.join("plugin.json"), r#"{"name":"my-plug"}"#).unwrap();
        fs::write(plugin_dir.join("hooks.json"), sample_rule("plug-rule")).unwrap();

        assert!(set_user_hook_enabled(&paths, &ws, &outside, "outside", false).is_err());
        set_user_hook_enabled(&paths, &ws, &hook_file, "my-rule", false).unwrap();
        assert!(!load_user_hooks(&paths.crustagent_home(), &ws)[0].spec.enabled());
        assert!(load_opted_in_plugin_hooks(&paths, &ws).is_empty());

        crate::brain::plugins::set_plugin_hooks_allowed(&paths, "my-plug", true).unwrap();
        let plug_hooks = load_opted_in_plugin_hooks(&paths, &ws);
        assert_eq!(plug_hooks.len(), 1);
        assert_eq!(plug_hooks[0].spec.name(), "plug-rule");
    }
}
