use super::command::{END_OPTIONS, Git, INDEX_FILE, WORK_TREE, git, isolated};
use anyhow::Result;
use git2::{ObjectFormat, Repository, RepositoryInitOptions};
use std::{path::Path, process::Command};
use tempfile::TempDir;

const FETCH_SNAPSHOT: [&str; 6] = [
    "fetch",
    "--depth=1",
    "--no-tags",
    "--no-write-fetch-head",
    "--no-recurse-submodules",
    END_OPTIONS,
];

/// A temporary Git repository removed with its generated files on drop.
#[derive(Debug)]
pub struct Scratch(TempDir);

impl Scratch {
    fn new(format: ObjectFormat) -> Result<Self> {
        let directory = tempfile::tempdir()?;
        let mut options = RepositoryInitOptions::new();
        options.external_template(false).object_format(format);
        Repository::init_opts(directory.path(), &options)?;
        Ok(Self(directory))
    }

    pub(super) fn path(&self) -> &Path {
        self.0.path()
    }

    pub(super) fn checkout(root: &Path, format: ObjectFormat, commit: &str) -> Result<Self> {
        let scratch = Self::new(format)?;
        git(scratch.path())
            .env("GIT_ALLOW_PROTOCOL", "file")
            .args(FETCH_SNAPSHOT)
            .arg(root)
            .arg(commit)
            .run()?;
        git(scratch.path()).args(["checkout", "--detach", commit, END_OPTIONS]).run()?;
        Ok(scratch)
    }

    // Materialize the merge using the original repository's filters and an isolated index.
    pub(super) fn preview(root: &Path, format: ObjectFormat, tree: &str) -> Result<Self> {
        let scratch = Self::new(format)?;
        git(root)
            .env(WORK_TREE, scratch.path())
            .env(INDEX_FILE, scratch.path().join(".git/index"))
            .args(["read-tree", "--reset", "-u", tree])
            .run()?;
        Ok(scratch)
    }

    /// Prepare a trusted program in this checkout. Keep the checkout alive until
    /// the program exits. This isolates ordinary build outputs, not arbitrary code.
    #[must_use]
    pub fn command(&self, binary: &str) -> Command {
        let mut command = isolated(self.0.path(), binary);
        command
            .env("PWD", self.0.path())
            .env_remove("CARGO_TARGET_DIR")
            .env_remove("CARGO_BUILD_TARGET_DIR")
            .env_remove("CARGO_BUILD_BUILD_DIR");
        command
    }
}
