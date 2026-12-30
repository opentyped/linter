use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use anyhow::{Result, ensure};
use git2::{Delta, Diff, Repository, Tree};

use super::{
    command::as_path,
    scratch::Scratch,
    snapshot::{Trees, lookup},
    update::Update,
};

/// Git could not combine local changes and the reviewed result.
#[derive(Clone, Debug)]
pub struct Conflict {
    /// Original project baseline.
    pub base: String,
    /// Reviewed snapshot.
    pub result: String,
}

impl std::fmt::Display for Conflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("accepted changes conflict with the original checkout")
    }
}

impl std::error::Error for Conflict {}

pub(super) type Review<'a> = dyn Fn(&Path) -> Result<()> + 'a;

/// Three-way application to the working directory. The user's index is never a merge input.
pub(super) struct Merge<'a> {
    git: &'a Repository,
    base: Tree<'a>,
    reviewed: Tree<'a>,
    conflict: Conflict,
}

impl<'a> Merge<'a> {
    pub(super) fn between(git: &'a Repository, base: &str, result: &str) -> Result<Self> {
        Ok(Self {
            git,
            base: lookup(git, base)?.tree()?,
            reviewed: lookup(git, result)?.tree()?,
            conflict: Conflict { base: base.into(), result: result.into() },
        })
    }

    pub(super) fn apply(&self, root: &Path, review: Option<&Review<'_>>) -> Result<()> {
        let scratch = tempfile::tempdir()?;
        let index = scratch.path().join("index");
        let visible = Trees::collect(root, &index)?.visible;
        let current =
            self.git.find_tree(git2::Oid::from_str_ext(&visible, self.git.object_format())?)?;
        let merged = self.combine(&current)?;
        let changes = self.git.diff_tree_to_tree(Some(&current), Some(&merged), None)?;
        if current.id() != self.base.id() {
            self.check_paths(&changes)?;
        }
        let update = Update::prepare(root, &changes)?;
        let result = merged.id().to_string();
        if let Some(review) = review {
            let preview = Scratch::preview(root, self.git.object_format(), &result)?;
            review(preview.path())?;
            ensure!(Trees::read(root)?.visible == visible, self.conflict.clone());
        }
        if visible != result {
            update.write(&index, &visible, &result)?;
        }
        Ok(())
    }

    pub(super) fn missing_from(&self, candidate: &str) -> Result<Option<PathBuf>> {
        let current = lookup(self.git, candidate)?.tree()?;
        let replay = self.git.merge_trees(&self.base, &current, &self.reviewed, None)?;
        let remaining = self.git.diff_tree_to_index(Some(&current), Some(&replay), None)?;
        // Conflicting hunks require human judgment. A clean outstanding hunk is missing.
        let missing = remaining.deltas().find(|d| d.status() != Delta::Conflicted);
        Ok(missing.and_then(|d| d.new_file().path().map(Path::to_owned)))
    }

    fn combine(&self, current: &Tree<'_>) -> Result<Tree<'a>> {
        if current.id() == self.base.id() {
            return Ok(self.reviewed.clone());
        }
        let mut index = self.git.merge_trees(&self.base, current, &self.reviewed, None)?;
        if index.has_conflicts() {
            let entries = index.conflicts()?.collect::<Result<Vec<_>, _>>()?;
            for entry in entries {
                let mut file = mode_only(entry).ok_or_else(|| self.conflict.clone())?;
                index.conflict_remove(as_path(&file.path)?)?;
                file.flags = 0;
                index.add(&file)?;
            }
        }
        ensure!(!index.has_conflicts(), self.conflict.clone());
        let tree = index.write_tree_to(self.git)?;
        Ok(self.git.find_tree(tree)?)
    }

    pub(super) fn diff(&self) -> Result<Diff<'a>> {
        let mut options = git2::DiffOptions::new();
        options.include_typechange(true);
        Ok(self.git.diff_tree_to_tree(
            Some(&self.base),
            Some(&self.reviewed),
            Some(&mut options),
        )?)
    }

    // Reject a merge that follows a local rename outside the reviewed paths.
    fn check_paths(&self, updates: &Diff<'_>) -> Result<()> {
        let review = self.diff()?;
        let allowed: BTreeSet<_> = review.deltas().filter_map(|d| d.new_file().path()).collect();
        ensure!(
            updates.deltas().all(|d| d.new_file().path().is_some_and(|p| allowed.contains(p))),
            self.conflict.clone()
        );
        Ok(())
    }
}

// libgit2 treats a chmod and a concurrent edit to a binary as a content conflict.
fn mode_only(entry: git2::IndexConflict) -> Option<git2::IndexEntry> {
    let (base, mut file, mut change) = (entry.ancestor?, entry.our?, entry.their?);
    if file.path != base.path
        || change.path != base.path
        || !matches!(base.mode, 0o100_644 | 0o100_755)
    {
        return None;
    }
    if file.id == base.id {
        std::mem::swap(&mut file, &mut change);
    }
    if change.id != base.id || file.mode != base.mode || (change.mode ^ base.mode) != 0o111 {
        return None;
    }
    file.mode = change.mode;
    Some(file)
}
