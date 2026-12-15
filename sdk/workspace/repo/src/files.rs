use std::path::Path;

use anyhow::{Context as _, Result};
use git2::{Repository, Status, StatusOptions};

/// The files of a Git repository, each once, sorted.
pub(crate) struct Files {
    /// Those it tracks, ignored or not, and those it would add. One that ends in `/` is a
    /// repository of its own.
    pub(crate) all: Vec<String>,
    /// Those it would add.
    pub(crate) untracked: Vec<String>,
}

impl Files {
    /// Every file of the Git repository `root` is in that is under it, by its path from `root`.
    pub(crate) fn of(root: &Path) -> Result<Self> {
        let git = Repository::discover(root).context("looking for the Git repository")?;
        let top = git.workdir().context("a bare repository has no files")?.canonicalize()?;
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
