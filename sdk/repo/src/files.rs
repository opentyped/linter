use std::path::Path;

use anyhow::{Context as _, Result};
use git2::{Repository, Status, StatusOptions};

/// The files of a Git repository, each once, sorted.
pub(crate) struct Files {
    /// Those it tracks, ignored or not, and those it would add.
    pub(crate) all: Vec<String>,
    /// Those it would add.
    pub(crate) untracked: Vec<String>,
}

/// Every file of the Git repository `root` is in that is under it, by its path from `root`.
pub(crate) fn files(root: &Path) -> Result<Files> {
    let git = Repository::discover(root).context("looking for the Git repository")?;
    let top = git.workdir().context("a bare repository has no files")?.canonicalize()?;
    let mut options = StatusOptions::new();
    options.include_untracked(true).recurse_untracked_dirs(true);
    let statuses = git.statuses(Some(&mut options))?;
    let new = statuses.iter().filter(|entry| entry.status().contains(Status::WT_NEW));
    let below = root.strip_prefix(&top)?;
    let paths = |paths: Vec<Vec<u8>>| {
        let mut files: Vec<String> = paths
            .into_iter()
            // A name that is not UTF-8 is in no spec.
            .filter_map(|path| String::from_utf8(path).ok())
            .filter_map(|it| Some(Path::new(&it).strip_prefix(below).ok()?.to_str()?.to_owned()))
            // What is tracked may be gone, and a submodule is a directory.
            .filter(|path| root.join(path).symlink_metadata().is_ok_and(|kind| !kind.is_dir()))
            .collect();
        files.sort_unstable();
        files.dedup();
        files
    };
    let untracked = paths(new.map(|entry| entry.path_bytes().to_vec()).collect());
    let mut all = paths(git.index()?.iter().map(|entry| entry.path).collect());
    all.extend_from_slice(&untracked);
    all.sort_unstable();
    Ok(Files { all, untracked })
}
