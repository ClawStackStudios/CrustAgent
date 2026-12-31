use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};

use serde::{Deserialize, Serialize};

use crate::brain::BrainPaths;

pub const IDENTITY_MAX_CHARS: usize = 1_000;
pub const SOUL_MAX_CHARS: usize = 2_000;
/// Un-raisable fixed cap for global USER.md (mirrors OpenClaw's USER_BOOTSTRAP_MAX_CHARS).
pub const USER_MAX_CHARS: usize = 4_000;
pub const TOOLS_MAX_CHARS: usize = 2_000;
pub const PROMOTED_MAX_CHARS: usize = 3_200;
pub const PROJECT_STORY_DIGEST_MAX_CHARS: usize = 2_800;
pub const NEAR_LIMIT_RATIO: f64 = 0.85;

const HEAD_RATIO: f64 = 0.75;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoreFileKind {
    Identity,
    Soul,
    User,
    Tools,
}

impl CoreFileKind {
    pub const ALL: [CoreFileKind; 4] = [
        CoreFileKind::Identity,
        CoreFileKind::Soul,
        CoreFileKind::User,
        CoreFileKind::Tools,
    ];

    pub fn filename(self) -> &'static str {
        match self {
            Self::Identity => "IDENTITY.md",
            Self::Soul => "SOUL.md",
            Self::User => "USER.md",
            Self::Tools => "TOOLS.md",
        }
    }

    pub fn max_chars(self) -> usize {
        match self {
            Self::Identity => IDENTITY_MAX_CHARS,
            Self::Soul => SOUL_MAX_CHARS,
            Self::User => USER_MAX_CHARS,
            Self::Tools => TOOLS_MAX_CHARS,
        }
    }

    pub fn from_filename(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "IDENTITY.MD" => Some(Self::Identity),
            "SOUL.MD" => Some(Self::Soul),
            "USER.MD" => Some(Self::User),
            "TOOLS.MD" => Some(Self::Tools),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadedCoreFile {
    pub kind: CoreFileKind,
    pub path: String,
    pub raw_chars: usize,
    pub max_chars: usize,
    pub near_limit: bool,
    pub truncated: bool,
    pub content: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CoreFilesBundle {
    pub files: Vec<LoadedCoreFile>,
    pub truncation_signature: Option<String>,
}

/// UTF-8-safe 75% head / 25% tail truncation using `char_indices()`.
pub fn trim_head_tail_utf8(input: &str, max_chars: usize, label: &str) -> (String, bool) {
    let trimmed = input.trim();
    let total_chars = trimmed.chars().count();
    if total_chars <= max_chars {
        return (trimmed.to_string(), false);
    }
    let marker = format!("\n\n[... truncated middle of {label} ({total_chars} > {max_chars} chars) ...]\n\n");
    let marker_chars = marker.chars().count();
    if max_chars <= marker_chars + 16 {
        let end = byte_index_at_char(trimmed, max_chars);
        return (trimmed[..end].to_string(), true);
    }
    let budget = max_chars - marker_chars;
    let head_chars = ((budget as f64) * HEAD_RATIO).floor() as usize;
    let tail_chars = budget.saturating_sub(head_chars);

    let head_end = byte_index_at_char(trimmed, head_chars);
    let tail_start = byte_index_at_char(trimmed, total_chars.saturating_sub(tail_chars));
    (format!("{}{}{}", &trimmed[..head_end], marker, &trimmed[tail_start..]), true)
}

fn byte_index_at_char(s: &str, char_pos: usize) -> usize {
    s.char_indices()
        .nth(char_pos)
        .map(|(idx, _)| idx)
        .unwrap_or(s.len())
}

fn is_symlink(path: &std::path::Path) -> bool {
    fs::symlink_metadata(path)
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false)
}

/// Passively load any present subset of global `~/.crustagent/{IDENTITY,SOUL,USER,TOOLS}.md`.
/// Never creates missing files and never inspects workspace directories.
pub fn load_global_core_files(paths: &BrainPaths) -> CoreFilesBundle {
    let mut files = Vec::new();
    let mut clipped = Vec::new();

    for kind in CoreFileKind::ALL {
        let path = paths.global_core_file_path(kind);
        if !path.is_file() || is_symlink(&path) {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        if raw.trim().is_empty() {
            continue;
        }
        let max_chars = kind.max_chars();
        let raw_chars = raw.trim().chars().count();
        let (content, truncated) = trim_head_tail_utf8(&raw, max_chars, kind.filename());
        let near_limit = (raw_chars as f64) >= (max_chars as f64) * NEAR_LIMIT_RATIO;
        if truncated {
            clipped.push(format!("{}:{raw_chars}/{max_chars}", kind.filename()));
        }
        files.push(LoadedCoreFile {
            kind,
            path: path.display().to_string(),
            raw_chars,
            max_chars,
            near_limit,
            truncated,
            content,
        });
    }

    let truncation_signature = if clipped.is_empty() {
        None
    } else {
        let mut hasher = DefaultHasher::new();
        clipped.hash(&mut hasher);
        Some(format!("{:016x}:{}", hasher.finish(), clipped.join(",")))
    };

    CoreFilesBundle {
        files,
        truncation_signature,
    }
}

pub fn render_core_files_section(bundle: &CoreFilesBundle) -> String {
    if bundle.files.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "\n\n## Global Operating Identity (CRUSTAGENT.md Level — ~/.crustagent/)\n",
    );
    for f in &bundle.files {
        out.push_str(&format!(
            "<CORE_FILE kind=\"{}\" path=\"{}\" chars=\"{}/{}\" truncated=\"{}\">\n{}\n</CORE_FILE>\n",
            f.kind.filename(),
            f.path,
            f.raw_chars,
            f.max_chars,
            f.truncated,
            f.content.trim()
        ));
    }
    out
}

/// Cheap `mtime` + length fingerprint of the 4 optional global core files so manual edits
/// immediately invalidate the per-conversation frozen prefix cache.
pub fn core_files_fingerprint(paths: &BrainPaths) -> String {
    let mut parts = Vec::with_capacity(4);
    for kind in CoreFileKind::ALL {
        let p = paths.global_core_file_path(kind);
        let sig = match fs::symlink_metadata(&p) {
            Ok(m) if m.is_file() && !m.file_type().is_symlink() => {
                let secs = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                format!("{}:{}:{}", kind.filename(), m.len(), secs)
            }
            _ => format!("{}:-", kind.filename()),
        };
        parts.push(sig);
    }
    parts.join("|")
}

/// Deterministic hard char floor on `global/promoted.md` injection (`<= 3,200` chars).
pub fn render_promoted_budgeted(raw: &str) -> String {
    let (trimmed, _) = trim_head_tail_utf8(raw, PROMOTED_MAX_CHARS, "promoted.md");
    trimmed
}

/// Trim `myStory.md` to a newest-tail digest (`<= 2,800` chars) so full history stays on disk
/// while keeping per-turn `messages[0]` bounded.
pub fn render_project_story_digest(raw: &str) -> (String, bool) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (String::new(), false);
    }
    let total_chars = trimmed.chars().count();
    if total_chars <= PROJECT_STORY_DIGEST_MAX_CHARS {
        return (trimmed.to_string(), false);
    }
    let tail_start = byte_index_at_char(
        trimmed,
        total_chars.saturating_sub(PROJECT_STORY_DIGEST_MAX_CHARS),
    );
    let digest = trimmed[tail_start..].trim_start();
    let out = format!(
        "_(Earlier project history omitted — {total_chars} chars total. Call `memory_search` or `brain_read_story` if prior context seems missing.)_\n\n{digest}"
    );
    (out, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn trim_head_tail_utf8_handles_multibyte_emoji_without_panic() {
        let content = format!("HEAD-{}🦀{}TAIL", "🦀".repeat(600), "é".repeat(600));
        let (trimmed, clipped) = trim_head_tail_utf8(&content, 400, "USER.md");
        assert!(clipped);
        assert!(trimmed.starts_with("HEAD-"));
        assert!(trimmed.ends_with("TAIL"));
        assert!(trimmed.contains("truncated middle of USER.md"));
        assert!(trimmed.chars().count() <= 400);
    }

    #[test]
    fn load_global_core_files_reads_subset_without_creating_missing() {
        let tmp = TempDir::new().unwrap();
        let brain_root = tmp.path().join("brain");
        let paths = BrainPaths::from_root(brain_root);
        paths.bootstrap().unwrap();

        assert!(!paths.global_identity_md().exists());
        assert!(!paths.global_soul_md().exists());
        assert!(!paths.global_user_md().exists());
        assert!(!paths.global_tools_md().exists());
        assert!(load_global_core_files(&paths).files.is_empty());

        std::fs::write(paths.global_user_md(), "Name: Lucas\nPrefer: concise answers").unwrap();
        let bundle = load_global_core_files(&paths);
        assert_eq!(bundle.files.len(), 1);
        assert_eq!(bundle.files[0].kind, CoreFileKind::User);
        assert!(!bundle.files[0].truncated);
        assert!(bundle.truncation_signature.is_none());
        assert!(!paths.global_identity_md().exists());
    }

    #[test]
    fn user_md_fixed_4k_cap_sets_truncation_signature() {
        let tmp = TempDir::new().unwrap();
        let paths = BrainPaths::from_root(tmp.path().join("brain"));
        paths.bootstrap().unwrap();
        let big = "a".repeat(USER_MAX_CHARS + 500);
        std::fs::write(paths.global_user_md(), big).unwrap();

        let bundle = load_global_core_files(&paths);
        assert_eq!(bundle.files.len(), 1);
        assert!(bundle.files[0].truncated);
        assert!(bundle.files[0].near_limit);
        assert!(bundle.truncation_signature.is_some());
        assert!(bundle.files[0].content.chars().count() <= USER_MAX_CHARS);
    }

    #[test]
    fn project_story_digest_keeps_tail_and_pointer() {
        let raw = format!("{}\nLAST_DECISION_KEEP", "x".repeat(PROJECT_STORY_DIGEST_MAX_CHARS + 400));
        let (digest, clipped) = render_project_story_digest(&raw);
        assert!(clipped);
        assert!(digest.contains("LAST_DECISION_KEEP"));
        assert!(digest.contains("brain_read_story"));
    }
}
