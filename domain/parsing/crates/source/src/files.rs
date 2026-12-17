use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use git2::{Repository, Status, StatusOptions};

/// The files of a Git repository, each once, sorted.
#[derive(Debug)]
pub struct Files {
    /// Those it tracks, ignored or not, and those it would add. One that ends in `/` is a
    /// repository of its own.
    pub all: Vec<String>,
    /// Those it would add.
    pub untracked: Vec<String>,
}

impl Files {
    /// The directory of the Git repository `directory` is in.
    ///
    /// # Errors
    ///
    /// When it is in none.
    pub fn root(directory: &Path) -> Result<PathBuf> {
        top(&open(directory)?)
    }

    /// Every file of the Git repository `root` is in that is under it, by its path from `root`.
    ///
    /// # Errors
    ///
    /// When it is in none.
    pub fn of(root: &Path) -> Result<Self> {
        let root = &root.canonicalize().with_context(|| root.display().to_string())?;
        let git = open(root)?;
        let top = top(&git)?;
        let mut options = StatusOptions::new();
        options.include_untracked(true).recurse_untracked_dirs(true);
        options.include_unmodified(true).exclude_submodules(true);
        let statuses = git.statuses(Some(&mut options))?;
        let below = root.strip_prefix(&top)?;
        let (mut all, mut untracked) = (Vec::new(), Vec::new());
        for entry in &statuses {
            let Some(path) = one(root, below, entry.path_bytes()) else { continue };
            if entry.status().contains(Status::WT_NEW) {
                untracked.push(path.clone());
            }
            all.push(path);
        }
        for paths in [&mut all, &mut untracked] {
            paths.sort_unstable();
            paths.dedup();
        }
        Ok(Self { all, untracked })
    }
}

fn open(directory: &Path) -> Result<Repository> {
    Repository::discover(directory).context("looking for the Git repository")
}

fn top(git: &Repository) -> Result<PathBuf> {
    Ok(git.workdir().context("a bare repository has no files")?.canonicalize()?)
}

/// The path from `root` of what Git calls `path`, when it is there and `below` the top as `root` is. A name
/// that is not UTF-8 is in no spec.
fn one(root: &Path, below: &Path, path: &[u8]) -> Option<String> {
    let path = Path::new(str::from_utf8(path).ok()?).strip_prefix(below).ok()?;
    let path = path.to_str()?.trim_end_matches('/');
    // What is tracked may be gone. Git lists all file by file, but for a repository inside this one.
    let is_inner = root.join(path).symlink_metadata().ok()?.is_dir();
    Some(if is_inner { format!("{path}/") } else { path.to_owned() })
}
