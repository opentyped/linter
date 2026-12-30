//! A Git working tree: where its top is, and what it lists.

mod entries;
mod entry;

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use git2::{Status, StatusOptions, Worktree};
use relative_path::RelativePathBuf;

pub use self::{entries::Entries, entry::Entry};

/// A Git working tree.
pub struct Repository {
    /// What Git knows of it.
    git: git2::Repository,
    /// Its top, its links resolved.
    top: PathBuf,
}

impl Repository {
    /// A working tree's per-directory exclusion file.
    pub const IGNORE: &str = ".gitignore";

    /// The one `directory` is in.
    ///
    /// # Errors
    ///
    /// When it is in none, or in a bare one: that has no files.
    pub fn open(directory: &Path) -> Result<Self> {
        let git =
            git2::Repository::discover(directory).map_err(|e| discovery_error(directory, e))?;
        let top = git
            .workdir()
            .with_context(|| {
                error::Error::failed_precondition(
                    "A bare Git repository has no working tree. Use -C to select a checkout.",
                )
            })?
            .canonicalize()?;
        Ok(Self { git, top })
    }

    /// Its top: nothing above it is of it.
    #[must_use]
    pub fn top(&self) -> &Path {
        &self.top
    }

    /// Files outside a project's sources that can add or remove entries without editing a source.
    /// A linked worktree owns its index and shares the repository's exclusions.
    #[must_use]
    pub fn membership_files(&self, project: &Path) -> Vec<PathBuf> {
        let mut files =
            vec![self.git.path().join("index"), self.git.commondir().join("info/exclude")];
        for parent in project.ancestors().skip(1).take_while(|dir| dir.starts_with(&self.top)) {
            files.push(parent.join(Self::IGNORE));
        }
        files
    }

    /// Whether Git ignores a path inside this working tree, including later negations.
    ///
    /// # Errors
    /// If the path lies outside the checkout or Git cannot evaluate the rules.
    pub fn ignores(&self, path: &Path) -> Result<bool> {
        Ok(self.git.status_should_ignore(path.strip_prefix(&self.top)?)?)
    }

    /// Keep the project at the same offset in both checkouts. Normalize paths
    /// beside definitions before adding that offset so they cannot leave the project.
    pub(super) fn worktree_build(project: &Path, path: &str) -> Option<(PathBuf, String)> {
        let module = RelativePathBuf::from_path(path).ok()?.normalize();
        if module.extension() != Some("wasm") {
            return None;
        }
        let checkout = Self::open(project).ok()?;
        let below = project.strip_prefix(checkout.top()).ok()?;
        let file = RelativePathBuf::from_path(below).ok()?.join(module).into_string();
        if file.split('/').any(|part| part.eq_ignore_ascii_case(".git") || part == "..") {
            return None;
        }
        let owner = checkout.containing_worktree()?;
        let relative = Path::new(&file);
        (checkout.ignored_build(relative) && owner.ignored_build(relative))
            .then_some((owner.top, file))
    }

    fn containing_worktree(&self) -> Option<Self> {
        let linked = Worktree::open_from_repository(&self.git).ok()?;
        linked.validate().ok()?;
        let parent = self.top.parent()?;
        let owner = Self::open(parent).ok()?;
        let common = self.git.commondir().canonicalize().ok()?;
        (linked.path().canonicalize().ok()? == self.top
            && parent.starts_with(owner.top())
            && owner.git.commondir().canonicalize().ok()? == common)
            .then_some(owner)
    }

    fn ignored_build(&self, path: &Path) -> bool {
        // Ignore rules also match tracked paths. Check every index stage, including conflicts.
        let Ok(index) = self.git.index() else { return false };
        self.git.status_should_ignore(path).unwrap_or(false)
            && (0..=3).all(|stage| index.get_path(path, stage).is_none())
    }

    /// What it lists under `directory`, by their paths from there.
    ///
    /// # Errors
    ///
    /// When `directory` is not there, or is not in it.
    pub fn entries(&self, directory: &Path) -> Result<Entries> {
        self.entries_with_deletions(directory, |_| {})
    }

    /// Also report tracked paths missing from the working tree, relative to `directory`.
    ///
    /// # Errors
    /// As for [`Self::entries`].
    pub fn entries_with_deletions(
        &self,
        directory: &Path,
        mut deleted: impl FnMut(&str),
    ) -> Result<Entries> {
        let directory =
            &directory.canonicalize().with_context(|| directory.display().to_string())?;
        let mut options = StatusOptions::new();
        options.include_untracked(true).recurse_untracked_dirs(true);
        options.include_unmodified(true).exclude_submodules(true);
        let statuses = self.git.statuses(Some(&mut options))?;
        let below = directory.strip_prefix(&self.top)?;
        let mut entries = Entries::default();
        for entry in &statuses {
            if entry.status().contains(Status::WT_DELETED)
                && let Ok(path) = entry.path()
                && let Ok(relative) = Path::new(path).strip_prefix(below)
                && let Some(path) = relative.to_str()
            {
                deleted(path);
            }
            let Some(one) = Entry::listed(directory, below, entry.path_bytes()) else { continue };
            entries.add(one, entry.status().contains(Status::WT_NEW));
        }
        entries.sort();
        Ok(entries)
    }
}

fn discovery_error(directory: &Path, cause: git2::Error) -> anyhow::Error {
    if cause.code() == git2::ErrorCode::NotFound && directory.is_dir() {
        return anyhow::Error::new(cause).context(missing_repository(directory));
    }
    anyhow::Error::new(cause).context("looking for the Git repository")
}

fn missing_repository(directory: &Path) -> error::Error {
    if directory.ancestors().any(|path| path.join(".git").symlink_metadata().is_ok()) {
        error::Error::failed_precondition(
            "Cannot open the Git working tree. Check the .git directory or worktree link.",
        )
    } else {
        error::Error::failed_precondition(
            "No Git repository found. Run `git init` in the project root or use -C to select a working tree.",
        )
    }
}
