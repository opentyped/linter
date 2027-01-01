//! Protect local files and permissions before Git updates the working tree.
use super::command::{Git, INDEX_FILE, git};
use anyhow::{Context, Result, ensure};
use git2::{Delta, Diff, FileMode};
use std::{
    collections::BTreeSet,
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

pub(super) struct Update<'a> {
    root: &'a Path,
    permissions: Vec<(PathBuf, fs::Permissions)>,
}

impl<'a> Update<'a> {
    pub(super) fn prepare(root: &'a Path, diff: &Diff<'_>) -> Result<Self> {
        let mut update = Self { root, permissions: Vec::new() };
        let mut removed = BTreeSet::new();
        let mut added = Vec::new();
        let mut directories = BTreeSet::new();
        for change in diff.deltas() {
            let path = change.new_file().path().context(super::command::MISSING_PATH)?;
            let old = change.old_file().mode();
            let new = change.new_file().mode();
            ensure!(
                old != FileMode::Commit && new != FileMode::Commit,
                "cannot apply submodule changes unstaged"
            );
            directories.insert(path.parent().context("invalid Git path")?);
            match change.status() {
                Delta::Added => added.push(path),
                Delta::Deleted => {
                    removed.insert(root.join(path));
                }
                #[cfg(unix)]
                Delta::Modified
                    if old == new && matches!(new, FileMode::Blob | FileMode::BlobExecutable) =>
                {
                    update.keep_mode(root.join(path))?;
                }
                _ => {}
            }
        }
        for path in added {
            update.check_target(path, &removed)?;
        }
        for dir in directories {
            let path = root.join(dir);
            if let Some(parent) = path.ancestors().find(|p| p.is_dir()) {
                ensure!(
                    !parent.metadata()?.permissions().readonly(),
                    "read-only directory {}",
                    parent.display()
                );
            }
        }
        Ok(update)
    }

    fn check_target(&self, path: &Path, removed: &BTreeSet<PathBuf>) -> Result<()> {
        let target = self.root.join(path);
        let mut entry = self.root.to_path_buf();
        for component in path {
            entry.push(component);
            let metadata = match entry.symlink_metadata() {
                Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
                result => result?,
            };
            if !metadata.is_dir() {
                let moved = metadata.is_file() && removed.contains(&entry.canonicalize()?);
                ensure!(
                    removed.contains(&entry) || moved,
                    "local file blocks {}",
                    target.display()
                );
                return Ok(());
            }
        }
        check_directory(&target, removed)
    }

    // Git stores only the executable bit. Retain private permissions on content edits.
    #[cfg(unix)]
    fn keep_mode(&mut self, path: PathBuf) -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let mode = path.symlink_metadata()?.permissions().mode() & 0o777;
        if !matches!(mode, 0o644 | 0o755) {
            self.permissions.push((path, fs::Permissions::from_mode(mode)));
        }
        Ok(())
    }

    pub(super) fn write(self, index: &Path, from: &str, to: &str) -> Result<()> {
        // Git handles working-tree encodings, line endings and clean/smudge filters.
        git(self.root).env(INDEX_FILE, index).args(["read-tree", "-m", "-u", from, to]).run()?;
        for (path, mode) in self.permissions {
            fs::set_permissions(path, mode)?;
        }
        Ok(())
    }
}

fn check_directory(dir: &Path, removed: &BTreeSet<PathBuf>) -> Result<()> {
    let mut contents = fs::read_dir(dir)?.peekable();
    ensure!(contents.peek().is_some(), "untracked directory blocks {}", dir.display());
    for entry in contents {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            check_directory(&entry.path(), removed)?;
        } else {
            ensure!(removed.contains(&entry.path()), "local files block {}", dir.display());
        }
    }
    Ok(())
}
