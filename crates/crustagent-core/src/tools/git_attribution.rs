use std::fs;
use std::path::{Path, PathBuf};

use crate::brain::types::GitAttributionConfig;
use crate::error::{CoreError, CoreResult};
use crate::security::redactor::Redactor;

const MAX_INTENT_CHARS: usize = 160;

/// Strip control characters, newlines, and angle brackets so values cannot inject extra git trailers.
pub fn sanitize_trailer_token(raw: &str) -> String {
    raw.chars()
        .filter(|c| *c != '<' && *c != '>')
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Format the `Co-Authored-By:` trailer from settings and optional active model id.
pub fn format_coauthor_trailer(
    cfg: &GitAttributionConfig,
    model_id: Option<&str>,
) -> Option<String> {
    if !cfg.enabled {
        return None;
    }
    let base_name = sanitize_trailer_token(&cfg.author_name);
    let email = sanitize_trailer_token(&cfg.author_email);
    if base_name.is_empty() || email.is_empty() {
        return None;
    }
    let display_name = if cfg.include_model {
        match model_id.map(str::trim).filter(|m| !m.is_empty()) {
            Some(m) => {
                let short = m.rsplit('/').next().unwrap_or(m);
                let safe_model = sanitize_trailer_token(short);
                if safe_model.is_empty() {
                    base_name
                } else {
                    format!("{base_name} ({safe_model})")
                }
            }
            None => base_name,
        }
    } else {
        base_name
    };
    Some(format!("Co-Authored-By: {display_name} <{email}>"))
}

/// Format the redacted, single-line `User-Intention:` trailer for 2-phase attribution.
pub fn format_intent_trailer(
    cfg: &GitAttributionConfig,
    session_intent: Option<&str>,
    redactor: &Redactor,
) -> Option<String> {
    if !cfg.enabled || !cfg.two_phase_format {
        return None;
    }
    let raw = session_intent?;
    let redacted = redactor.redact(raw);
    let cleaned: String = redacted
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.is_empty() {
        return None;
    }
    let capped: String = cleaned.chars().take(MAX_INTENT_CHARS).collect();
    Some(format!("User-Intention: {}", capped.trim_end()))
}

/// Collect active attribution trailers in deterministic order (`User-Intention:` before `Co-Authored-By:`).
pub fn build_trailers(
    cfg: &GitAttributionConfig,
    model_id: Option<&str>,
    session_intent: Option<&str>,
    redactor: &Redactor,
) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(intent) = format_intent_trailer(cfg, session_intent, redactor) {
        out.push(intent);
    }
    if let Some(coauthor) = format_coauthor_trailer(cfg, model_id) {
        out.push(coauthor);
    }
    out
}

/// Materialize a content-hashed, scoped hooks directory containing `trailers.txt` and `prepare-commit-msg`.
pub fn materialize_hooks_dir(trailers: &[String]) -> CoreResult<PathBuf> {
    if trailers.is_empty() {
        return Err(CoreError::Validation("no git attribution trailers provided".into()));
    }
    let content = format!("{}\n", trailers.join("\n"));
    let hash = fnv1a_64_hex(content.as_bytes());
    let dir = std::env::temp_dir().join("crustagent-git-hooks").join(hash);
    fs::create_dir_all(&dir)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(0o700));
    }

    let trailers_path = dir.join("trailers.txt");
    if !trailers_path.exists() {
        fs::write(&trailers_path, content.as_bytes())?;
    }

    let hook_path = dir.join("prepare-commit-msg");
    if !hook_path.exists() {
        fs::write(&hook_path, HOOK_SCRIPT)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&hook_path, fs::Permissions::from_mode(0o755))?;
        }
    }
    Ok(dir)
}

/// Build `GIT_CONFIG_*` env overrides pointing `core.hooksPath` to `hooks_dir`, preserving existing entries.
pub fn git_config_env_overrides(hooks_dir: &Path, existing_count: usize) -> Vec<(String, String)> {
    let idx = existing_count;
    vec![
        ("GIT_CONFIG_COUNT".to_string(), (idx + 1).to_string()),
        (format!("GIT_CONFIG_KEY_{idx}"), "core.hooksPath".to_string()),
        (
            format!("GIT_CONFIG_VALUE_{idx}"),
            hooks_dir.to_string_lossy().into_owned(),
        ),
    ]
}

/// Resolve per-command env overrides for agent-executed commands (empty when disabled).
pub fn resolve_env_for_run(
    cfg: &GitAttributionConfig,
    model_id: Option<&str>,
    session_intent: Option<&str>,
    redactor: &Redactor,
) -> Vec<(String, String)> {
    let trailers = build_trailers(cfg, model_id, session_intent, redactor);
    if trailers.is_empty() {
        return Vec::new();
    }
    match materialize_hooks_dir(&trailers) {
        Ok(dir) => {
            let existing = std::env::var("GIT_CONFIG_COUNT")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            git_config_env_overrides(&dir, existing)
        }
        Err(e) => {
            tracing::warn!("failed to materialize git attribution hook: {e}");
            Vec::new()
        }
    }
}

/// Wrap a persistent-shell command so `GIT_CONFIG_*` applies only to that command invocation.
pub fn wrap_persistent_env_prefix(env_overrides: &[(String, String)]) -> String {
    if env_overrides.is_empty() {
        return String::new();
    }
    let mut parts = Vec::with_capacity(env_overrides.len());
    for (k, v) in env_overrides {
        parts.push(format!("{k}='{}'", v.replace('\'', "'\\''")));
    }
    format!("export {}; ", parts.join(" "))
}

const HOOK_SCRIPT: &str = r#"#!/bin/sh
# CrustAgent scoped prepare-commit-msg hook (never modifies repo .git/hooks)
MSG_FILE="$1"
HOOK_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
TRAILERS_FILE="$HOOK_DIR/trailers.txt"

# Chain existing repository hook first if present and executable
REPO_HOOK="$(git rev-parse --git-path hooks/prepare-commit-msg 2>/dev/null || true)"
if [ -n "$REPO_HOOK" ] && [ -x "$REPO_HOOK" ] && [ "$REPO_HOOK" != "$0" ]; then
    "$REPO_HOOK" "$@" || exit $?
fi

[ -f "$MSG_FILE" ] || exit 0
[ -f "$TRAILERS_FILE" ] || exit 0

while IFS= read -r trailer || [ -n "$trailer" ]; do
    [ -n "$trailer" ] || continue
    git interpret-trailers --in-place --if-exists addIfDifferent --trailer "$trailer" "$MSG_FILE" 2>/dev/null || true
done < "$TRAILERS_FILE"

exit 0
"#;

fn fnv1a_64_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[test]
    fn formats_coauthor_and_intent_with_sanitization() {
        let cfg = GitAttributionConfig::default();
        let redactor = Redactor::default();
        assert_eq!(
            format_coauthor_trailer(&cfg, Some("anthropic/claude-sonnet-4")).as_deref(),
            Some("Co-Authored-By: CrustAgent <372530285+CrustAgent@users.noreply.github.com>")
        );
        let mut with_model = cfg.clone();
        with_model.include_model = true;
        assert_eq!(
            format_coauthor_trailer(&with_model, Some("anthropic/claude-sonnet-4")).as_deref(),
            Some("Co-Authored-By: CrustAgent (claude-sonnet-4) <372530285+CrustAgent@users.noreply.github.com>")
        );
        let mut injected = cfg.clone();
        injected.author_name = "Crust\nEvil <x>".into();
        injected.author_email = "a@b.c\r\nBad: 1".into();
        assert_eq!(
            format_coauthor_trailer(&injected, None).as_deref(),
            Some("Co-Authored-By: Crust Evil x <a@b.c Bad: 1>")
        );
        assert_eq!(
            format_intent_trailer(&cfg, Some("  Add\n  git   attribution  "), &redactor).as_deref(),
            Some("User-Intention: Add git attribution")
        );
        let mut disabled = cfg;
        disabled.enabled = false;
        assert!(build_trailers(&disabled, None, Some("hi"), &redactor).is_empty());
    }

    #[test]
    fn temp_repo_hook_adds_and_deduplicates_trailers() {
        let tmp = std::env::temp_dir().join(format!("ca-git-attr-test-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&tmp).unwrap();
        let run = |args: &[&str], env: &[(String, String)]| {
            let mut c = Command::new("git");
            c.args(args).current_dir(&tmp);
            for (k, v) in env {
                c.env(k, v);
            }
            let out = c.output().unwrap();
            assert!(out.status.success(), "git {:?} failed: {}", args, String::from_utf8_lossy(&out.stderr));
            String::from_utf8_lossy(&out.stdout).into_owned()
        };

        run(&["init"], &[]);
        run(&["config", "user.name", "Lucas"], &[]);
        run(&["config", "user.email", "lucas@example.com"], &[]);
        fs::write(tmp.join("a.txt"), "hello").unwrap();
        run(&["add", "a.txt"], &[]);

        let cfg = GitAttributionConfig::default();
        let env = resolve_env_for_run(&cfg, None, Some("Wire git attribution"), &Redactor::default());
        assert!(!env.is_empty());

        run(&["commit", "-m", "feat: test\n\nExecution:\n- Added file"], &env);
        let msg = run(&["log", "-1", "--format=%B"], &[]);
        assert_eq!(msg.matches("Co-Authored-By: CrustAgent <372530285+CrustAgent@users.noreply.github.com>").count(), 1);
        assert_eq!(msg.matches("User-Intention: Wire git attribution").count(), 1);

        // Amend should not duplicate trailers
        run(&["commit", "--amend", "--no-edit"], &env);
        let amended = run(&["log", "-1", "--format=%B"], &[]);
        assert_eq!(amended.matches("Co-Authored-By: CrustAgent <372530285+CrustAgent@users.noreply.github.com>").count(), 1);
        assert_eq!(amended.matches("User-Intention: Wire git attribution").count(), 1);
        assert!(!tmp.join(".git/hooks/prepare-commit-msg").exists());

        let _ = fs::remove_dir_all(&tmp);
    }
}
