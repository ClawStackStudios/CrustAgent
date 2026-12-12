use std::collections::VecDeque;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{CoreError, CoreResult};

const MAX_SYMLINK_HOPS: usize = 40;
const MAX_GIT_FILE_BYTES: u64 = 4096;
const MAX_HEAD_BYTES: u64 = 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BoundaryClass {
    InsideWorkspace,
    InsideAllowedExternal { matched_dir: PathBuf },
    OutsideBoundary,
}

#[derive(Debug, Clone)]
pub struct ResolvedPath {
    pub raw: String,
    pub canonical: PathBuf,
    pub exists: bool,
    pub class: BoundaryClass,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitMetadata {
    pub is_worktree: bool,
    pub git_dir: PathBuf,
    pub git_common_dir: PathBuf,
    pub branch: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WorkspaceBoundary {
    workspace_root: PathBuf,
    allowed_external_dirs: Vec<PathBuf>,
    brain_root: PathBuf,
    git: Option<GitMetadata>,
}

impl WorkspaceBoundary {
    pub fn new(
        workspace_root: &Path,
        allowed_external_dirs: &[PathBuf],
        brain_root: &Path,
    ) -> CoreResult<Self> {
        let canonical_root = canonicalize_existing_dir(workspace_root)?;
        let mut canonical_allowed = Vec::new();
        for dir in allowed_external_dirs {
            if let Ok(canon) = canonicalize_existing_dir(dir) {
                if canon != Path::new("/") {
                    canonical_allowed.push(canon);
                }
            }
        }
        let canonical_brain = canonicalize_walking(brain_root)?;
        let git = inspect_git_worktree(&canonical_root);
        Ok(Self {
            workspace_root: canonical_root,
            allowed_external_dirs: canonical_allowed,
            brain_root: canonical_brain,
            git,
        })
    }

    pub fn workspace_root(&self) -> &Path {
        &self.workspace_root
    }

    pub fn allowed_external_dirs(&self) -> &[PathBuf] {
        &self.allowed_external_dirs
    }

    pub fn brain_root(&self) -> &Path {
        &self.brain_root
    }

    pub fn git(&self) -> Option<&GitMetadata> {
        self.git.as_ref()
    }

    /// Resolve a requested path relative to `workspace_root` (or `base_dir` if provided)
    /// using an iterative component-walker that resolves existing AND dangling symlinks
    /// left-to-right before applying `..` pops.
    pub fn resolve(&self, raw: &str) -> CoreResult<ResolvedPath> {
        self.resolve_from(raw, &self.workspace_root)
    }

    pub fn resolve_from(&self, raw: &str, base_dir: &Path) -> CoreResult<ResolvedPath> {
        if raw.is_empty() || raw.contains('\0') {
            return Err(CoreError::Validation(
                "path must be non-empty and free of NUL bytes".into(),
            ));
        }

        // Fail closed on `~otheruser/...`
        if raw.starts_with('~') && raw != "~" && !raw.starts_with("~/") {
            return Ok(ResolvedPath {
                raw: raw.to_string(),
                canonical: PathBuf::from(raw),
                exists: false,
                class: BoundaryClass::OutsideBoundary,
            });
        }

        let expanded = if raw == "~" {
            dirs::home_dir().ok_or_else(|| {
                CoreError::BoundaryViolation("cannot resolve home directory for '~'".into())
            })?
        } else if let Some(rest) = raw.strip_prefix("~/") {
            let home = dirs::home_dir().ok_or_else(|| {
                CoreError::BoundaryViolation("cannot resolve home directory for '~/'".into())
            })?;
            home.join(rest)
        } else {
            let p = Path::new(raw);
            if p.is_absolute() {
                p.to_path_buf()
            } else {
                base_dir.join(p)
            }
        };

        let canonical = canonicalize_walking(&expanded)?;
        let exists = fs::symlink_metadata(&canonical).is_ok();
        let class = self.classify(&canonical);

        Ok(ResolvedPath {
            raw: raw.to_string(),
            canonical,
            exists,
            class,
        })
    }

    pub fn classify(&self, canonical: &Path) -> BoundaryClass {
        if canonical.starts_with(&self.workspace_root) {
            return BoundaryClass::InsideWorkspace;
        }
        for ext in &self.allowed_external_dirs {
            if canonical.starts_with(ext) {
                return BoundaryClass::InsideAllowedExternal {
                    matched_dir: ext.clone(),
                };
            }
        }
        BoundaryClass::OutsideBoundary
    }

    /// True if the canonical path touches `.git` or any descendant inside `.git/**`.
    pub fn is_protected_git_internal(&self, canonical: &Path) -> bool {
        canonical
            .components()
            .any(|c| matches!(c, Component::Normal(seg) if seg == ".git"))
    }

    /// True if the canonical path touches `.crustagent/**` (T12 customization self-modification guard).
    pub fn is_protected_crustagent_internal(&self, canonical: &Path) -> bool {
        canonical
            .components()
            .any(|c| matches!(c, Component::Normal(seg) if seg == ".crustagent"))
    }

    /// True if the canonical path lies inside `~/.crustagent/brain` (or `~/.crustagent` home).
    pub fn is_inside_brain(&self, canonical: &Path) -> bool {
        canonical.starts_with(&self.brain_root)
            || self
                .brain_root
                .parent()
                .filter(|home| home.file_name() == Some(std::ffi::OsStr::new(".crustagent")))
                .map(|home| canonical.starts_with(home))
                .unwrap_or(false)
    }
}

pub fn canonicalize_existing_dir(path: &Path) -> CoreResult<PathBuf> {
    let canonical = fs::canonicalize(path).map_err(|e| {
        CoreError::Validation(format!(
            "cannot canonicalize directory '{}': {e}",
            path.display()
        ))
    })?;
    if !canonical.is_dir() {
        return Err(CoreError::Validation(format!(
            "path '{}' is not a directory",
            canonical.display()
        )));
    }
    Ok(canonical)
}

/// Iterative component-walker resolving existing and dangling symlinks left-to-right
/// before applying `..` pops, preventing dangling-symlink escapes and lexical-`..` bugs.
pub fn canonicalize_walking(path: &Path) -> CoreResult<PathBuf> {
    let abs = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };

    let mut queue: VecDeque<PathBuf> = abs
        .components()
        .map(|c| PathBuf::from(c.as_os_str()))
        .collect();
    let mut resolved = PathBuf::new();
    let mut symlink_hops = 0usize;

    while let Some(seg) = queue.pop_front() {
        let comp = match seg.components().next() {
            Some(c) => c,
            None => continue,
        };
        match comp {
            Component::Prefix(p) => resolved.push(p.as_os_str()),
            Component::RootDir => resolved.push(Component::RootDir.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            Component::Normal(name) => {
                resolved.push(name);
                match fs::symlink_metadata(&resolved) {
                    Ok(meta) if meta.file_type().is_symlink() => {
                        symlink_hops += 1;
                        if symlink_hops > MAX_SYMLINK_HOPS {
                            return Err(CoreError::BoundaryViolation(format!(
                                "symlink loop detected resolving '{}'",
                                path.display()
                            )));
                        }
                        let target = fs::read_link(&resolved)?;
                        resolved.pop();
                        let expanded_target = if target.is_absolute() {
                            resolved.clear();
                            target
                        } else {
                            target
                        };
                        let parts: Vec<PathBuf> = expanded_target
                            .components()
                            .map(|c| PathBuf::from(c.as_os_str()))
                            .collect();
                        for part in parts.into_iter().rev() {
                            queue.push_front(part);
                        }
                    }
                    Ok(_) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => {
                        return Err(CoreError::BoundaryViolation(format!(
                            "failed to inspect path '{}': {e}",
                            resolved.display()
                        )));
                    }
                }
            }
        }
    }

    debug_assert!(!resolved
        .components()
        .any(|c| matches!(c, Component::CurDir | Component::ParentDir)));
    Ok(resolved)
}

/// Inspect `.git` directory or worktree `.git` file without widening workspace confinement.
pub fn inspect_git_worktree(canonical_root: &Path) -> Option<GitMetadata> {
    let dot_git = canonical_root.join(".git");
    let meta = fs::symlink_metadata(&dot_git).ok()?;

    let (git_dir, git_common_dir, is_worktree) = if meta.is_dir() {
        let dir = fs::canonicalize(&dot_git).ok()?;
        (dir.clone(), dir, false)
    } else if meta.is_file() {
        let raw = read_capped_string(&dot_git, MAX_GIT_FILE_BYTES)?;
        let line = raw.lines().next()?.trim();
        let gitdir_str = line.strip_prefix("gitdir:")?.trim();
        let git_path = Path::new(gitdir_str);
        let full_git = if git_path.is_absolute() {
            git_path.to_path_buf()
        } else {
            canonical_root.join(git_path)
        };
        let git_dir = fs::canonicalize(&full_git).ok()?;
        let commondir_file = git_dir.join("commondir");
        if commondir_file.is_file() {
            let rel_common = read_capped_string(&commondir_file, MAX_GIT_FILE_BYTES)?;
            let common_raw = Path::new(rel_common.trim());
            let full_common = if common_raw.is_absolute() {
                common_raw.to_path_buf()
            } else {
                git_dir.join(common_raw)
            };
            let common = fs::canonicalize(&full_common).ok()?;
            (git_dir, common, true)
        } else {
            // Submodule (.git/modules/<name>) has no `commondir`
            (git_dir.clone(), git_dir, false)
        }
    } else {
        return None;
    };

    let branch = parse_git_head_branch(&git_dir.join("HEAD"));
    Some(GitMetadata {
        is_worktree,
        git_dir,
        git_common_dir,
        branch,
    })
}

fn read_capped_string(path: &Path, limit: u64) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    let mut buf = String::new();
    file.take(limit).read_to_string(&mut buf).ok()?;
    Some(buf)
}

fn parse_git_head_branch(head_path: &Path) -> Option<String> {
    let content = read_capped_string(head_path, MAX_HEAD_BYTES)?;
    let line = content.lines().next()?.trim();
    if let Some(ref_path) = line.strip_prefix("ref: ") {
        Some(
            ref_path
                .strip_prefix("refs/heads/")
                .unwrap_or(ref_path)
                .to_string(),
        )
    } else if line.len() >= 7 {
        Some(format!("detached@{}", &line[..7]))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn classifies_inside_traversal_and_prefix_collision() {
        let tmp = TempDir::new().unwrap();
        let ws = tmp.path().join("proj");
        let evil = tmp.path().join("proj_evil");
        let ext = tmp.path().join("shared_lib");
        let brain = tmp.path().join("brain");
        fs::create_dir_all(&ws).unwrap();
        fs::create_dir_all(&evil).unwrap();
        fs::create_dir_all(&ext).unwrap();
        fs::create_dir_all(&brain).unwrap();

        let b = WorkspaceBoundary::new(&ws, &[ext.clone()], &brain).unwrap();
        assert_eq!(
            b.resolve("src/main.rs").unwrap().class,
            BoundaryClass::InsideWorkspace
        );
        assert_eq!(
            b.resolve("../proj_evil/secret.txt").unwrap().class,
            BoundaryClass::OutsideBoundary
        );
        assert_eq!(
            b.resolve("newdir/../../proj_evil/x.txt").unwrap().class,
            BoundaryClass::OutsideBoundary
        );
        let ext_res = b.resolve(ext.join("file.rs").to_str().unwrap()).unwrap();
        assert!(matches!(
            ext_res.class,
            BoundaryClass::InsideAllowedExternal { .. }
        ));
    }

    #[cfg(unix)]
    #[test]
    fn catches_dangling_symlink_escape_and_symlink_loops() {
        use std::os::unix::fs::symlink;
        let tmp = TempDir::new().unwrap();
        let ws = tmp.path().join("ws");
        let outside = tmp.path().join("outside");
        let brain = tmp.path().join("brain");
        fs::create_dir_all(&ws).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::create_dir_all(&brain).unwrap();

        // Dangling symlink pointing to non-existent file outside workspace
        symlink(outside.join("pwn.txt"), ws.join("escape_link")).unwrap();
        let b = WorkspaceBoundary::new(&ws, &[], &brain).unwrap();
        let res = b.resolve("escape_link").unwrap();
        assert_eq!(res.class, BoundaryClass::OutsideBoundary);
        assert!(res.canonical.starts_with(fs::canonicalize(&outside).unwrap()));

        // Symlink loop -> BoundaryViolation (ELOOP)
        symlink(ws.join("loop_b"), ws.join("loop_a")).unwrap();
        symlink(ws.join("loop_a"), ws.join("loop_b")).unwrap();
        assert!(b.resolve("loop_a").is_err());
    }

    #[test]
    fn distinguishes_linked_worktree_from_submodule_and_standard_repo() {
        let tmp = TempDir::new().unwrap();
        let main_repo = tmp.path().join("repo");
        let main_git = main_repo.join(".git");
        let wt_meta = main_git.join("worktrees").join("feat");
        let wt_dir = tmp.path().join("repo-feat");
        fs::create_dir_all(&wt_meta).unwrap();
        fs::create_dir_all(&wt_dir).unwrap();
        fs::write(main_git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(wt_meta.join("HEAD"), "ref: refs/heads/feat/gate\n").unwrap();
        fs::write(wt_meta.join("commondir"), "../..\n").unwrap();
        fs::write(
            wt_dir.join(".git"),
            format!("gitdir: {}\n", wt_meta.display()),
        )
        .unwrap();

        let main_meta = inspect_git_worktree(&fs::canonicalize(&main_repo).unwrap()).unwrap();
        assert!(!main_meta.is_worktree);
        assert_eq!(main_meta.branch.as_deref(), Some("main"));

        let wt = inspect_git_worktree(&fs::canonicalize(&wt_dir).unwrap()).unwrap();
        assert!(wt.is_worktree);
        assert_eq!(wt.branch.as_deref(), Some("feat/gate"));
        assert_eq!(wt.git_common_dir, main_meta.git_common_dir);
    }

    #[test]
    fn detects_protected_git_internal_paths() {
        let tmp = TempDir::new().unwrap();
        let ws = tmp.path().join("ws");
        let brain = tmp.path().join("brain");
        fs::create_dir_all(ws.join(".git/hooks")).unwrap();
        fs::create_dir_all(&brain).unwrap();
        let b = WorkspaceBoundary::new(&ws, &[], &brain).unwrap();
        let hook = b.resolve(".git/hooks/pre-commit").unwrap();
        assert!(b.is_protected_git_internal(&hook.canonical));
        let src = b.resolve("src/lib.rs").unwrap();
        assert!(!b.is_protected_git_internal(&src.canonical));
    }
}
