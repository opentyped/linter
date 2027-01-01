use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};

use super::command::{Git, INCLUDE_SUBMODULES, LS_FILES, NUL, QUIET, UPDATE_REFS, as_path, git};
use super::snapshot::Trees;

const OWNER: &str = "stopslop-worktree";

// Resolve the registration anew for each operation. A stored path alone says
// nothing about the repository, owner or branch currently at that location.
#[derive(Debug, Eq, PartialEq)]
pub(super) struct Checkout {
    dir: PathBuf,
    admin: PathBuf,
    pub(super) head: String,
    tree: git2::Oid,
}

impl Checkout {
    pub(super) fn linked(dir: &Path, common: &Path) -> Result<Self> {
        ensure!(dir.symlink_metadata()?.is_dir(), "expected a worktree directory");
        let dir = dir.canonicalize()?;
        let git = git2::Repository::open(&dir)?;
        let admin = git.path().canonicalize()?;
        ensure!(
            git.is_worktree()
                && admin.parent() == Some(common.join("worktrees").as_path())
                && dir.join(".git").symlink_metadata()?.is_file()
                && git.workdir().context("missing Git worktree")?.canonicalize()? == dir,
            "not a linked worktree of this repository"
        );
        ensure!(git.head_detached()?, "expected detached HEAD");
        let head = git.head()?.peel_to_commit()?;
        Ok(Self { dir, admin, head: head.id().to_string(), tree: head.tree_id() })
    }

    pub(super) fn claim(&self) -> Result<()> {
        fs::write(self.admin.join(OWNER), self.dir.as_os_str().as_encoded_bytes())?;
        Ok(())
    }

    pub(super) fn check_owner(&self, root: &Path) -> Result<()> {
        ensure!(self.dir != root, "cannot modify the original checkout");
        ensure!(
            fs::read(self.admin.join(OWNER)).context("unowned worktree")?
                == self.dir.as_os_str().as_encoded_bytes(),
            "worktree ownership mismatch"
        );
        Ok(())
    }

    pub(super) fn verify(&self, expected: &str) -> Result<()> {
        ensure!(self.head == expected, "snapshot HEAD changed");
        self.check_clean()
    }

    pub(super) fn check_clean(&self) -> Result<()> {
        ensure!(!self.admin.join("MERGE_HEAD").try_exists()?, "merge in progress");
        let dir = &self.dir;
        ensure!(
            git(dir)
                .args(["status", "--porcelain", NUL, "-uall", INCLUDE_SUBMODULES])
                .run()?
                .is_empty()
                && Trees::read(dir)?.visible == self.tree.to_string(),
            "snapshot worktree has uncommitted changes"
        );
        Ok(())
    }

    pub(super) fn advance(&self, id: &str) -> Result<()> {
        // A busy index would make the mixed reset fail after advancing HEAD.
        ensure!(!self.admin.join("index.lock").try_exists()?, "worktree index is locked");
        git(&self.dir).args(UPDATE_REFS).args(["HEAD", id, &self.head]).run()?;
        git(&self.dir).args(["reset", "--mixed", QUIET, id]).run()?;
        Ok(())
    }

    // Git's ignored list misses entries such as an incomplete nested .git
    // directory. Check what removal would delete against what Git can see.
    pub(super) fn check_ignored(&self, owned: impl Fn(&Path) -> bool) -> Result<()> {
        let files = git(&self.dir).args([LS_FILES, "-c", "-o", "--exclude-standard", NUL]).run()?;
        let visible = files.split(|&b| b == 0).map(as_path).collect::<Result<BTreeSet<_>>>()?;
        let mut pending = vec![self.dir.clone()];
        while let Some(dir) = pending.pop() {
            for item in fs::read_dir(dir)? {
                let item = item?;
                let path = item.path();
                let relative = path.strip_prefix(&self.dir)?;
                if relative == Path::new(".git") {
                    continue;
                }
                let kind = item.file_type()?;
                if kind.is_dir() {
                    pending.push(path);
                } else if !visible.contains(relative) {
                    ensure!(
                        kind.is_file() && owned(relative),
                        "snapshot worktree contains ignored files including {}",
                        relative.display()
                    );
                }
            }
        }
        Ok(())
    }
}
