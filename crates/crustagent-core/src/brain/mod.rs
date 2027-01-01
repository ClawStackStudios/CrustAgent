pub mod bootstrap_budget;
#[cfg(test)]
mod bootstrap_budget_tests;
pub mod customizations;
pub mod db;
pub mod default_templates;
pub mod distiller;
pub mod dreamer;
pub mod history;
pub mod plugins;
pub mod repo;
pub mod repo_brain;
pub mod repo_chat;
pub mod repo_chat_archive;
pub mod repo_chat_fork;
pub mod session_story;
pub mod story;
pub mod story_markdown;
pub mod transcript;
pub mod types;
pub mod workflows;

use std::fs;
use std::path::{Path, PathBuf};

use crate::brain::default_templates::{
    DEFAULT_GLOBAL_CRUSTAGENT_MD, DEFAULT_INTERVIEW_SKILL_MD, DEFAULT_SESSION_CLOSE_SKILL_MD,
    DEFAULT_SESSION_OPEN_SKILL_MD, DEFAULT_STORY_SKILL_MD,
};
use crate::error::{CoreError, CoreResult};

#[derive(Debug, Clone)]
pub struct BrainPaths {
    root: PathBuf,
}

impl BrainPaths {
    pub fn default_home() -> CoreResult<Self> {
        let home = dirs::home_dir().ok_or_else(|| {
            CoreError::Io("unable to locate user home directory for ~/.crustagent/brain".into())
        })?;
        Ok(Self {
            root: home.join(".crustagent").join("brain"),
        })
    }

    pub fn from_root(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Parent `~/.crustagent` directory (strict `0700`, sibling outside `brain/`).
    pub fn crustagent_home(&self) -> PathBuf {
        self.root
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.root.clone())
    }

    pub fn global_crustagent_md(&self) -> PathBuf {
        self.crustagent_home().join("CRUSTAGENT.md")
    }

    pub fn global_agents_md(&self) -> PathBuf {
        self.crustagent_home().join("AGENTS.md")
    }

    pub fn global_identity_md(&self) -> PathBuf {
        self.crustagent_home().join("IDENTITY.md")
    }

    pub fn global_soul_md(&self) -> PathBuf {
        self.crustagent_home().join("SOUL.md")
    }

    pub fn global_user_md(&self) -> PathBuf {
        self.crustagent_home().join("USER.md")
    }

    pub fn global_tools_md(&self) -> PathBuf {
        self.crustagent_home().join("TOOLS.md")
    }

    pub fn global_core_file_path(&self, kind: bootstrap_budget::CoreFileKind) -> PathBuf {
        match kind {
            bootstrap_budget::CoreFileKind::Identity => self.global_identity_md(),
            bootstrap_budget::CoreFileKind::Soul => self.global_soul_md(),
            bootstrap_budget::CoreFileKind::User => self.global_user_md(),
            bootstrap_budget::CoreFileKind::Tools => self.global_tools_md(),
        }
    }

    /// Dedicated agent customization root: `~/.crustagent/agent/`.
    pub fn agent_dir(&self) -> PathBuf {
        self.crustagent_home().join("agent")
    }

    /// Reserved directory for the workspace-less Global Chat Session (`~/.crustagent/global/`).
    pub fn global_session_dir(&self) -> PathBuf {
        self.crustagent_home().join("global")
    }

    /// Returns true if `root_path` points to the reserved Global Chat Session directory.
    pub fn is_global_workspace_root(&self, root_path: &str) -> bool {
        let global_dir = self.global_session_dir();
        if Path::new(root_path) == global_dir {
            return true;
        }
        match (fs::canonicalize(root_path), fs::canonicalize(&global_dir)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
    }

    pub fn global_rules_dir(&self) -> PathBuf {
        self.agent_dir().join("rules")
    }

    pub fn global_skills_dir(&self) -> PathBuf {
        self.agent_dir().join("skills")
    }

    pub fn global_plugins_dir(&self) -> PathBuf {
        self.agent_dir().join("plugins")
    }

    pub fn global_workflows_dir(&self) -> PathBuf {
        self.agent_dir().join("workflows")
    }

    pub fn global_hooks_dir(&self) -> PathBuf {
        self.agent_dir().join("hooks")
    }

    pub fn global_plugin_data_dir(&self) -> PathBuf {
        self.agent_dir().join("plugin-data")
    }

    pub fn global_config_json_path(&self) -> PathBuf {
        self.crustagent_home().join("config.json")
    }

    pub fn history_jsonl_path(&self) -> PathBuf {
        self.crustagent_home().join("history.jsonl")
    }

    pub fn vault_path(&self) -> PathBuf {
        self.crustagent_home().join("vault.enc")
    }

    pub fn vault_key_path(&self) -> PathBuf {
        self.crustagent_home().join(".vault.key")
    }

    pub fn db_path(&self) -> PathBuf {
        self.root.join("crustagent.db")
    }

    pub fn global_dir(&self) -> PathBuf {
        self.root.join("global")
    }

    pub fn global_promoted_path(&self) -> PathBuf {
        self.global_dir().join("promoted.md")
    }

    pub fn global_user_profile_path(&self) -> PathBuf {
        self.root.join("user_profile.json")
    }

    pub fn projects_dir(&self) -> PathBuf {
        self.root.join("projects")
    }

    pub fn project_dir(&self, workspace_id: &str) -> PathBuf {
        self.projects_dir().join(workspace_id)
    }

    pub fn project_story_path(&self, workspace_id: &str) -> PathBuf {
        self.project_dir(workspace_id).join("myStory.md")
    }

    /// Container for per-conversation working brains: `~/.crustagent/brain/conversations/`.
    pub fn conversations_dir(&self) -> PathBuf {
        self.root.join("conversations")
    }

    /// Per-conversation working brain: `~/.crustagent/brain/conversations/<conversation-id>/`.
    pub fn conversation_dir(&self, conversation_id: &str) -> PathBuf {
        self.conversations_dir().join(conversation_id)
    }

    pub fn conversation_story_path(&self, conversation_id: &str) -> PathBuf {
        self.conversation_dir(conversation_id).join("story.md")
    }

    pub fn conversation_user_profile_path(&self, conversation_id: &str) -> PathBuf {
        self.conversation_dir(conversation_id).join("user_profile.json")
    }

    pub fn conversation_artifacts_dir(&self, conversation_id: &str) -> PathBuf {
        self.conversation_dir(conversation_id).join("artifacts")
    }

    pub fn conversation_scratch_dir(&self, conversation_id: &str) -> PathBuf {
        self.conversation_dir(conversation_id).join("scratch")
    }

    pub fn conversation_transcript_full_path(&self, conversation_id: &str) -> PathBuf {
        self.conversation_dir(conversation_id).join("transcript_full.jsonl")
    }

    pub fn conversation_transcript_compact_path(&self, conversation_id: &str) -> PathBuf {
        self.conversation_dir(conversation_id).join("transcript_compact.jsonl")
    }

    /// Idempotently bootstrap `~/.crustagent/` & `~/.crustagent/brain/` with strict `0700`/`0600` perms,
    /// rejecting pre-planted symlinks at parent/root.
    pub fn bootstrap(&self) -> CoreResult<()> {
        let home = self.crustagent_home();
        ensure_real_dir(&home)?;
        ensure_real_dir(&self.agent_dir())?;

        // Migrate legacy root-level agent dirs (`~/.crustagent/<name>`) into `~/.crustagent/agent/<name>`
        // BEFORE creating empty destination directories so populated dirs rename cleanly.
        for name in ["rules", "skills", "plugins", "workflows", "hooks", "plugin-data"] {
            let src = home.join(name);
            let dst = self.agent_dir().join(name);
            if src.is_dir()
                && !dst.exists()
                && !fs::symlink_metadata(&src).map(|m| m.file_type().is_symlink()).unwrap_or(false)
            {
                let _ = fs::rename(&src, &dst);
            }
        }

        ensure_real_dir(&self.global_rules_dir())?;
        ensure_real_dir(&self.global_skills_dir())?;
        ensure_real_dir(&self.global_plugins_dir())?;
        ensure_real_dir(&self.global_workflows_dir())?;
        ensure_real_dir(&self.global_hooks_dir())?;
        ensure_real_dir(&self.global_plugin_data_dir())?;
        ensure_real_dir(&self.root)?;
        ensure_real_dir(&self.global_dir())?;
        ensure_real_dir(&self.global_session_dir())?;
        ensure_real_dir(&self.projects_dir())?;
        ensure_real_dir(&self.conversations_dir())?;

        // Migrate any loose UUID conversation directories from `brain/<uuid>` into `brain/conversations/<uuid>`.
        if let Ok(entries) = fs::read_dir(&self.root) {
            for entry in entries.flatten() {
                let src = entry.path();
                if !src.is_dir()
                    || fs::symlink_metadata(&src).map(|m| m.file_type().is_symlink()).unwrap_or(false)
                {
                    continue;
                }
                let Some(name_str) = src.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if uuid::Uuid::parse_str(name_str).is_err() {
                    continue;
                }
                let dst = self.conversations_dir().join(name_str);
                if !dst.exists() {
                    let _ = fs::rename(&src, &dst);
                }
            }
        }

        let promoted = self.global_promoted_path();
        if !promoted.exists() {
            write_file_0600(
                &promoted,
                b"# Global Promoted Memory\n<!-- crustagent:managed tier=promoted -->\n",
            )?;
        }

        let global_crustagent = self.global_crustagent_md();
        if !global_crustagent.exists() {
            write_file_0600(&global_crustagent, DEFAULT_GLOBAL_CRUSTAGENT_MD.as_bytes())?;
        }

        seed_skill_if_missing(
            &self.global_skills_dir().join("session-open"),
            DEFAULT_SESSION_OPEN_SKILL_MD,
        )?;
        seed_skill_if_missing(
            &self.global_skills_dir().join("session-close"),
            DEFAULT_SESSION_CLOSE_SKILL_MD,
        )?;
        seed_skill_if_missing(
            &self.global_skills_dir().join("story"),
            DEFAULT_STORY_SKILL_MD,
        )?;
        seed_skill_if_missing(
            &self.global_skills_dir().join("interview"),
            DEFAULT_INTERVIEW_SKILL_MD,
        )?;

        sweep_stale_temps(&home);
        sweep_stale_temps(&self.global_dir());
        sweep_stale_temps(&self.projects_dir());
        Ok(())
    }
}

fn seed_skill_if_missing(skill_dir: &Path, content: &str) -> CoreResult<()> {
    ensure_real_dir(skill_dir)?;
    let skill_md = skill_dir.join("SKILL.md");
    if !skill_md.exists() {
        write_file_0600(&skill_md, content.as_bytes())?;
    }
    Ok(())
}

/// Ensure `<workspace>/.crustagent/{rules,skills,plugins}` exists idempotently when registering/opening a project.
pub fn ensure_workspace_crustagent_dir(workspace_root: &Path) -> CoreResult<()> {
    let base = workspace_root.join(".crustagent");
    for dir in [
        base.clone(),
        base.join("rules"),
        base.join("workflows"),
        base.join("skills"),
        base.join("plugins"),
        base.join("hooks"),
    ] {
        if let Ok(meta) = fs::symlink_metadata(&dir) {
            if meta.file_type().is_symlink() {
                return Err(CoreError::BoundaryViolation(format!(
                    "refusing symlinked workspace .crustagent dir '{}'",
                    dir.display()
                )));
            }
        } else {
            fs::create_dir_all(&dir)?;
        }
    }
    Ok(())
}

pub fn ensure_real_dir(path: &Path) -> CoreResult<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(CoreError::BoundaryViolation(format!(
                    "refusing to use symlinked brain directory '{}'",
                    path.display()
                )));
            }
            if !meta.is_dir() {
                return Err(CoreError::Io(format!(
                    "brain path '{}' exists and is not a directory",
                    path.display()
                )));
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(path)?;
        }
        Err(e) => return Err(CoreError::from(e)),
    }
    set_dir_0700(path)?;
    Ok(())
}

pub fn set_dir_0700(path: &Path) -> CoreResult<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

pub fn set_file_0600(path: &Path) -> CoreResult<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if path.exists() {
            fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
        }
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

pub fn write_file_0600(path: &Path, bytes: &[u8]) -> CoreResult<()> {
    use std::io::Write;
    let mut opts = fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut file = opts.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    set_file_0600(path)?;
    Ok(())
}

fn sweep_stale_temps(dir: &Path) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with(".tmp.") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}
