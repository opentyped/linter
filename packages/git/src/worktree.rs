use std::fs;
use std::path::Path;

use anyhow::{Context, Result, ensure};

use super::checkout::Checkout;
use super::command::{CONFIG, DIFF, END_OPTIONS, Git, NAME_ONLY, NUL, check, git, names};
use super::snapshot::{BASELINE, Trees, ensure_retained, lookup, retain, validate};

const UNMERGED: [&str; 4] = [DIFF, NAME_ONLY, "--diff-filter=U", NUL];
const WORKTREE: &str = "worktree";

/// A detached checkout belonging to one repository.
#[derive(Clone, Copy, Debug)]
pub struct Worktree<'a> {
    root: &'a Path,
    common: &'a Path,
    dir: &'a Path,
}

impl<'a> Worktree<'a> {
    pub(super) fn new(root: &'a Path, common: &'a Path, dir: &'a Path) -> Self {
        Self { root, common, dir }
    }

    /// Create a detached checkout at a previously nonexistent path.
    ///
    /// # Errors
    /// If the commit, destination or checkout is unavailable.
    pub fn allocate(&self, base: &str) -> Result<()> {
        validate(self.root, base)?;
        let dir = std::path::absolute(self.dir)?;
        if let Some(parent) = dir.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::create_dir(&dir).context("snapshot destination must be new")?;
        let added = git(self.root)
            .args([WORKTREE, "add", "--detach", END_OPTIONS])
            .arg(&dir)
            .arg(base)
            .run();
        if let Err(error) = added {
            // Only undo our empty reservation. Git may already have removed it.
            drop(fs::remove_dir(&dir));
            return Err(error);
        }
        Checkout::linked(&dir, self.common)?.claim()
    }

    /// Retain the checkout's visible files under a fresh label and advance its
    /// detached HEAD and index, leaving the working files in place. If the index
    /// contains a distinct intermediate version, keep that snapshot too.
    ///
    /// # Errors
    /// On an unowned checkout, unresolved paths, duplicate label or Git error.
    pub fn capture(&self, run: &str, label: &str) -> Result<String> {
        self.propose(run, label)?.accept(*self)
    }

    /// Retain the visible files without changing HEAD or the index. Save a separate
    /// staged snapshot only when the index differs from both HEAD and the visible files.
    /// Drop the proposal if verification fails. Run cleanup releases the retained refs.
    ///
    /// # Errors
    /// The checkout is foreign, contains a conflict or the label already exists.
    pub fn propose(&self, run: &str, label: &str) -> Result<Proposal> {
        let prior = self.owned()?;
        ensure!(
            label != BASELINE && !label.starts_with("staged/") && label != "staged",
            "reserved snapshot label"
        );
        let (id, trees) = retain(self.root, self.dir, run, label, Some(&prior.head))?;
        Ok(Proposal { id, prior, trees })
    }

    /// Check ownership, detached HEAD and cleanliness, including untracked paths.
    ///
    /// # Errors
    /// If the worktree is dirty, missing, foreign, or at another commit.
    pub fn verify(&self, expected: &str) -> Result<()> {
        self.owned()?.verify(expected)
    }

    /// Before the final [`Proposal::accept`], check for ignored files that would
    /// block release. Edits and pending merges are allowed. Pass a predicate on
    /// checkout-relative paths matching only regular files the caller owns and
    /// will remove before release, or `|_| false` for none.
    ///
    /// This does not change the checkout or grant permission to delete anything.
    /// Keep the checkout exclusive through acceptance and release.
    ///
    /// # Errors
    /// The checkout is foreign, inspection failed or an unowned ignored entry remains.
    pub fn check_ignored(&self, owned: impl Fn(&Path) -> bool) -> Result<()> {
        self.owned()?.check_ignored(owned)
    }

    /// Remove only a clean, owned checkout at a retained snapshot. Never force
    /// removal. Ignored files also prevent deletion.
    ///
    /// # Errors
    /// If verification fails, ignored files remain or Git refuses removal.
    pub fn release(&self, expected: &str) -> Result<()> {
        let checkout = self.owned()?;
        checkout.verify(expected)?;
        checkout.check_ignored(|_| false)?;
        let dir = self.dir;
        ensure_retained(dir, expected)?;
        git(self.root).args([WORKTREE, "remove", END_OPTIONS]).arg(dir.canonicalize()?).run()?;
        Ok(())
    }

    /// Three-way merge a sibling into a clean coordinator checkout. The unique
    /// common ancestor must be `base`. Returns unresolved paths, leaving conflict
    /// markers and index stages in place. Stage resolutions, then call `capture`
    /// before the next integration. A successful clean merge also needs capture.
    ///
    /// Move ignored files out of the coordinator before merging.
    ///
    /// # Errors
    /// If ownership, cleanliness, ancestry or Git execution checks fail.
    pub fn integrate(&self, base: &str, sibling: &str) -> Result<Vec<String>> {
        let checkout = self.owned()?;
        checkout.check_clean()?;
        // Git can overwrite ignored files even with --no-overwrite-ignore.
        checkout.check_ignored(|_| false)?;
        let repo = git2::Repository::open(self.root)?;
        let base = lookup(&repo, base)?.id();
        let other = lookup(&repo, sibling)?.id();
        let head = lookup(&repo, &checkout.head)?.id();
        let ancestors = repo.merge_bases(head, other)?;
        ensure!(ancestors.as_ref() == [base], "sibling does not share the expected baseline");
        merge_sibling(self.dir, sibling)
    }

    /// Check ownership of the detached checkout, permitting in-progress edits.
    ///
    /// # Errors
    /// The checkout is missing, foreign, or no longer detached.
    pub fn check_owner(&self) -> Result<()> {
        self.owned().map(drop)
    }

    /// Unmerged paths while integrating a retained sibling snapshot.
    ///
    /// # Errors
    /// The checkout is not owned by this repository or Git cannot read its index.
    pub fn conflicts(&self) -> Result<Vec<String>> {
        self.owned()?;
        names(&git(self.dir).args(UNMERGED).run()?)
    }

    fn owned(&self) -> Result<Checkout> {
        let checkout = Checkout::linked(self.dir, self.common)?;
        checkout.check_owner(self.root)?;
        Ok(checkout)
    }
}

fn merge_sibling(dir: &Path, sibling: &str) -> Result<Vec<String>> {
    let output = git(dir)
        .args([CONFIG, "rerere.enabled=false", CONFIG, "merge.autoStash=false"])
        .args(["merge", "--no-ff", "--no-commit", "--no-edit", "--no-overwrite-ignore", sibling])
        .output()?;
    if output.status.success() {
        return Ok(Vec::new());
    }
    let paths = git(dir).args(UNMERGED).run()?;
    if output.status.code() != Some(1) || paths.is_empty() {
        check(&output)?;
    }
    Ok(paths
        .split(|&b| b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| String::from_utf8_lossy(p).into_owned())
        .collect())
}

/// A retained snapshot still under review. Its checkout may continue to change.
#[derive(Debug)]
pub struct Proposal {
    id: String,
    prior: Checkout,
    trees: Trees,
}

impl Proposal {
    /// Commit to inspect, compare or verify.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Advance the detached checkout only if it still matches the reviewed versions.
    ///
    /// # Errors
    /// The checkout differs from the one reviewed, its index is locked or the
    /// snapshot was discarded. If the mixed reset fails after HEAD advances,
    /// inspect HEAD and the index before retrying. No automatic rollback occurs.
    pub fn accept(self, checkout: Worktree<'_>) -> Result<String> {
        let dir = checkout.dir;
        ensure!(
            checkout.owned()? == self.prior && Trees::read(dir)? == self.trees,
            "checkout changed during verification"
        );
        ensure_retained(dir, &self.id)?;
        self.prior.advance(&self.id)?;
        Ok(self.id)
    }
}
