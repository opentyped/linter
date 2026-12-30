use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};

use super::diff::Changes;
use super::scratch::Scratch;
use super::snapshot::{self, lookup};
use super::worktree::Worktree;

/// A repository and the original checkout to which accepted work is applied.
pub struct Repository {
    objects: git2::Repository,
    root: PathBuf,
    common: PathBuf,
}

impl Repository {
    /// Discover the enclosing checkout, including a linked or unborn one.
    ///
    /// # Errors
    /// If Git cannot resolve the repository or working directory.
    pub fn open(root: &Path) -> Result<Self> {
        let objects = git2::Repository::discover(root)?;
        let root = objects.workdir().context("expected a Git working directory")?.canonicalize()?;
        let common = objects.commondir().canonicalize()?;
        Ok(Self { objects, root, common })
    }

    /// Canonical path of the original checkout.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Retain the current Git-visible files as the root commit for a new run.
    /// The original branch and index are left alone, even before the first commit.
    ///
    /// # Errors
    /// If the run already exists, its name is invalid or snapshotting fails.
    pub fn baseline(&self, run: &str) -> Result<String> {
        let (id, _) = snapshot::retain(&self.root, &self.root, run, snapshot::BASELINE, None)?;
        Ok(id)
    }

    /// Atomically remove only the private refs for this run. Release worktrees first.
    ///
    /// # Errors
    /// If the run name is invalid, Git fails or any listed ref changed during cleanup.
    pub fn cleanup(&self, run: &str) -> Result<()> {
        snapshot::cleanup(&self.root, run)
    }

    /// Address a worktree. Each operation checks its own ownership requirements.
    #[must_use]
    pub fn worktree<'a>(&'a self, dir: &'a Path) -> Worktree<'a> {
        Worktree::new(&self.root, &self.common, dir)
    }

    /// Make a private, disposable checkout of exactly one captured commit.
    /// No worktree registration, refs or writable objects are shared with the project.
    ///
    /// # Errors
    /// The commit is unknown or Git cannot create the local checkout.
    pub fn scratch(&self, commit: &str) -> Result<Scratch> {
        lookup(&self.objects, commit)?;
        Scratch::checkout(&self.root, self.objects.object_format(), commit)
    }

    /// Compare a reviewed snapshot against its baseline.
    ///
    /// Review an edit before it touches the original checkout.
    ///
    /// ```
    /// # fn main() -> anyhow::Result<()> {
    /// use snapshots::Repository;
    /// use std::fs;
    ///
    /// let temp = tempfile::tempdir()?;
    /// let root = temp.path().join("project");
    /// git2::Repository::init(&root)?;
    /// let file = root.join("price.txt");
    /// fs::write(&file, "10")?;
    /// let repo = Repository::open(&root)?;
    /// let base = repo.baseline("pricing")?;
    /// let dir = temp.path().join("worker");
    /// let worker = repo.worktree(&dir);
    /// worker.allocate(&base)?;
    /// fs::write(dir.join("price.txt"), "12")?;
    /// let result = worker.capture("pricing", "raise")?;
    /// worker.release(&result)?;
    ///
    /// let changes = repo.changes(&base, &result)?;
    /// assert_eq!(changes.changed()?, ["price.txt"]);
    /// assert_eq!(fs::read_to_string(&file)?, "10");
    /// fs::write(&file, "11")?; // A local edit arrived during review.
    /// assert!(changes.apply().unwrap_err().is::<snapshots::Conflict>());
    /// assert_eq!(fs::read_to_string(&file)?, "11");
    /// repo.cleanup("pricing")?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Either identifier is invalid or does not name a commit in this repository.
    pub fn changes<'a>(&'a self, base: &'a str, result: &'a str) -> Result<Changes<'a>> {
        lookup(&self.objects, base)?;
        lookup(&self.objects, result)?;
        Ok(Changes { git: &self.objects, root: &self.root, base, result })
    }

    /// Paths in a snapshot, including files with unusual characters.
    ///
    /// # Errors
    /// The commit is unknown or a path is not valid UTF-8.
    pub fn files(&self, commit: &str) -> Result<Vec<String>> {
        let tree = lookup(&self.objects, commit)?.tree()?;
        let mut files = git2::Index::new_ext(self.objects.object_format())?;
        files.read_tree(&tree)?;
        files.iter().map(|entry| Ok(String::from_utf8(entry.path)?)).collect()
    }

    /// Read one ordinary file from a snapshot without allocating another checkout.
    ///
    /// # Errors
    /// The commit or blob is missing.
    pub fn file(&self, commit: &str, path: &str) -> Result<Vec<u8>> {
        let tree = lookup(&self.objects, commit)?.tree()?;
        let file = tree.get_path(Path::new(path))?;
        Ok(self.objects.find_blob(file.id())?.content().to_vec())
    }
}
