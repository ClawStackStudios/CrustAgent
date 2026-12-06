pub mod db;
pub mod repo;
pub mod repo_brain;
pub mod repo_chat;
pub mod story;
pub mod story_markdown;
pub mod types;

use std::fs;
use std::path::{Path, PathBuf};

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

    pub fn projects_dir(&self) -> PathBuf {
        self.root.join("projects")
    }

    pub fn project_dir(&self, workspace_id: &str) -> PathBuf {
        self.projects_dir().join(workspace_id)
    }

    pub fn project_story_path(&self, workspace_id: &str) -> PathBuf {
        self.project_dir(workspace_id).join("myStory.md")
    }

    pub fn conversations_dir(&self) -> PathBuf {
        self.root.join("conversations")
    }

    pub fn conversation_dir(&self, conversation_id: &str) -> PathBuf {
        self.conversations_dir().join(conversation_id)
    }

    pub fn conversation_artifacts_dir(&self, conversation_id: &str) -> PathBuf {
        self.conversation_dir(conversation_id).join("artifacts")
    }

    /// Idempotently bootstrap `~/.crustagent/brain/` with strict `0700` dir & `0600` file perms,
    /// rejecting pre-planted symlinks at parent/root.
    pub fn bootstrap(&self) -> CoreResult<()> {
        if let Some(parent) = self.root.parent() {
            ensure_real_dir(parent)?;
        }
        ensure_real_dir(&self.root)?;
        ensure_real_dir(&self.global_dir())?;
        ensure_real_dir(&self.projects_dir())?;
        ensure_real_dir(&self.conversations_dir())?;

        let promoted = self.global_promoted_path();
        if !promoted.exists() {
            write_file_0600(
                &promoted,
                b"# Global Promoted Memory\n<!-- crustagent:managed tier=promoted -->\n",
            )?;
        }

        sweep_stale_temps(&self.global_dir());
        sweep_stale_temps(&self.projects_dir());
        Ok(())
    }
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
