//! A Git working tree: where its top is, and what it lists.

mod entries;
mod entry;

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use git2::{Status, StatusOptions};

pub use self::{entries::Entries, entry::Entry};

/// A Git working tree.
pub struct Repository {
    /// What Git knows of it.
    git: git2::Repository,
    /// Its top, its links resolved.
    top: PathBuf,
}

impl Repository {
    /// The one `directory` is in.
    ///
    /// # Errors
    ///
    /// When it is in none, or in a bare one: that has no files.
    pub fn open(directory: &Path) -> Result<Self> {
        let git =
            git2::Repository::discover(directory).context("looking for the Git repository")?;
        let top = git.workdir().context("a bare repository has no files")?.canonicalize()?;
        Ok(Self { git, top })
    }

    /// Its top: nothing above it is of it.
    #[must_use]
    pub fn top(&self) -> &Path {
        &self.top
    }

    /// What it lists under `directory`, by their paths from there.
    ///
    /// # Errors
    ///
    /// When `directory` is not there, or is not in it.
    pub fn entries(&self, directory: &Path) -> Result<Entries> {
        let directory =
            &directory.canonicalize().with_context(|| directory.display().to_string())?;
        let mut options = StatusOptions::new();
        options.include_untracked(true).recurse_untracked_dirs(true);
        options.include_unmodified(true).exclude_submodules(true);
        let statuses = self.git.statuses(Some(&mut options))?;
        let below = directory.strip_prefix(&self.top)?;
        let mut entries = Entries::default();
        for entry in &statuses {
            let Some(one) = Entry::listed(directory, below, entry.path_bytes()) else { continue };
            entries.add(one, entry.status().contains(Status::WT_NEW));
        }
        entries.sort();
        Ok(entries)
    }
}
