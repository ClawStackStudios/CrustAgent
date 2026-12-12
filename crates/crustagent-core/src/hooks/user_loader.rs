use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use tracing::warn;

use crate::hooks::types::{HookLayer, HookSpec, LoadedHook};

#[derive(Deserialize)]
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

    let global_dir = crustagent_home.join("hooks");
    load_hooks_dir(&global_dir, HookLayer::Global, &mut out);

    let legacy_global = crustagent_home.join("hooks.json");
    if legacy_global.is_file() {
        load_hooks_file(&legacy_global, HookLayer::Global, &mut out);
    }

    let workspace_dir = workspace_root.join(".crustagent").join("hooks");
    load_hooks_dir(&workspace_dir, HookLayer::Workspace, &mut out);

    out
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
}
