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
        let statuses = git.statuses(Some(&mut options))?;
        let new = statuses.iter().filter(|entry| entry.status().contains(Status::WT_NEW));
        let below = root.strip_prefix(&top)?;
        let paths = |paths: Vec<Vec<u8>>| {
            let mut files: Vec<String> =
                paths.into_iter().filter_map(|path| one(&git, root, below, path)).collect();
            files.sort_unstable();
            files.dedup();
            files
        };
        let untracked = paths(new.map(|entry| entry.path_bytes().to_vec()).collect());
        let mut all = paths(git.index()?.iter().map(|entry| entry.path).collect());
        all.extend_from_slice(&untracked);
        all.sort_unstable();
        Ok(Self { all, untracked })
    }
}

fn open(directory: &Path) -> Result<Repository> {
    Repository::discover(directory).context("looking for the Git repository")
}

fn top(git: &Repository) -> Result<PathBuf> {
    Ok(git.workdir().context("a bare repository has no files")?.canonicalize()?)
}

/// The path from `root` of what `git` calls `path`, when it is there and `below` the top as
/// `root` is. A name that is not UTF-8 is in no spec.
fn one(git: &Repository, root: &Path, below: &Path, path: Vec<u8>) -> Option<String> {
    let full = String::from_utf8(path).ok()?;
    let path =
        Path::new(&full).strip_prefix(below).ok()?.to_str()?.trim_end_matches('/').to_owned();
    // What is tracked may be gone.
    if !root.join(&path).symlink_metadata().ok()?.is_dir() {
        return Some(path);
    }
    // Git lists all file by file, but for a repository inside this one. A submodule is held to
    // its own spec.
    let is_module = git.find_submodule(full.trim_end_matches('/')).is_ok();
    Some(format!("{path}/")).filter(|_| !is_module)
}
