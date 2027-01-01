use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};

use super::apply::Merge;
use super::command::{BINARY_PATCH, DIFF, END_OPTIONS, Git, INCLUDE_SUBMODULES, NO_EXT_DIFF, git};

const NAME_STATUS: &str = "--name-status";

/// A byte-bounded, UTF-8 display of Git output. Use [`Changes::patch`] for replay.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diff {
    /// At most the requested number of UTF-8 bytes.
    pub text: String,
    /// Whether more output was available.
    pub truncated: bool,
}

/// Two verified commits in the same repository, in review order.
#[derive(Clone, Copy)]
pub struct Changes<'a> {
    pub(super) git: &'a git2::Repository,
    pub(super) root: &'a Path,
    pub(super) base: &'a str,
    pub(super) result: &'a str,
}

impl Changes<'_> {
    /// Apply accepted changes to the original files without updating the index.
    /// Merge against a fresh snapshot first so conflicts, even in a later file,
    /// leave all files alone. A merge that would change an unreviewed path
    /// is a conflict. The caller must exclude concurrent writers.
    ///
    /// # Errors
    /// On unresolved entries, conflicts, submodule changes or Git errors.
    pub fn apply(&self) -> Result<()> {
        Merge::between(self.git, self.base, self.result)?.apply(self.root, None)
    }

    /// Check the exact merge with local edits in a temporary directory before writing.
    ///
    /// # Errors
    /// Like [`Self::apply`], or if verification fails or local files change during review.
    pub fn apply_checked(&self, review: impl Fn(&Path) -> Result<()>) -> Result<()> {
        Merge::between(self.git, self.base, self.result)?.apply(self.root, Some(&review))
    }

    /// First path where replaying this change would still make a clean edit.
    /// Overlapping conflict resolutions need a separate review.
    ///
    /// # Errors
    /// If a snapshot is missing or Git cannot compute the merge.
    pub fn missing_from(&self, candidate: &str) -> Result<Option<std::path::PathBuf>> {
        if candidate == self.result {
            return Ok(None);
        }
        Merge::between(self.git, self.base, self.result)?.missing_from(candidate)
    }

    /// Display a unified diff, bounded in bytes.
    ///
    /// # Errors
    /// If Git cannot produce the diff.
    pub fn diff(&self, limit: usize) -> Result<Diff> {
        self.display("--patch", limit)
    }

    /// Display Git's name-status list, bounded in bytes.
    ///
    /// # Errors
    /// If Git cannot produce the list.
    pub fn name_status(&self, limit: usize) -> Result<Diff> {
        self.display(NAME_STATUS, limit)
    }

    /// Changed paths. Moves count both the old and new names for scope checks.
    ///
    /// # Errors
    /// An invalid snapshot, unreadable path or Git failure.
    pub fn changed(&self) -> Result<Vec<String>> {
        let merge = Merge::between(self.git, self.base, self.result)?;
        merge
            .diff()?
            .deltas()
            .map(|delta| {
                let path = delta.new_file().path_bytes().context(super::command::MISSING_PATH)?;
                Ok(std::str::from_utf8(path)?.to_owned())
            })
            .collect()
    }

    /// Stream a patch without retaining its body. Pass a bounded reader for a preview.
    ///
    /// # Errors
    /// The snapshots are unavailable or the reader fails.
    pub fn stream<T>(
        &self,
        summary: bool,
        read: impl FnOnce(&mut dyn Read) -> Result<T>,
    ) -> Result<T> {
        let options: &[&str] = if summary { &[NAME_STATUS] } else { &BINARY_PATCH };
        self.read_output(options, |stdout| {
            let value = read(stdout)?;
            let stopped = stdout.read(&mut [0_u8; 1]).ok() != Some(0);
            Ok((value, stopped))
        })
    }

    /// Produce the full binary-capable patch, without a display limit.
    ///
    /// # Errors
    /// If Git cannot produce the patch.
    pub fn patch(&self) -> Result<Vec<u8>> {
        self.difference(&BINARY_PATCH).run()
    }

    fn difference(&self, options: &[&str]) -> Command {
        let mut cmd = git(self.root);
        cmd.args([DIFF, NO_EXT_DIFF, "--no-textconv", "--no-color", "--no-relative"])
            .args(["--src-prefix=a/", "--dst-prefix=b/", INCLUDE_SUBMODULES])
            .args(options)
            .args([self.base, self.result, END_OPTIONS]);
        cmd
    }

    fn display(&self, format: &str, limit: usize) -> Result<Diff> {
        self.read_output(&[format], |stdout| {
            let mut bytes = Vec::new();
            stdout.take(limit.saturating_add(1) as u64).read_to_end(&mut bytes)?;
            Ok((Diff::bounded(&bytes, limit), bytes.len() > limit))
        })
    }

    // A reader that stops early or fails must still reap the producer.
    fn read_output<T>(
        &self,
        options: &[&str],
        read: impl FnOnce(&mut dyn Read) -> Result<(T, bool)>,
    ) -> Result<T> {
        let mut cmd = self.difference(options);
        let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let mut stdout = child.stdout.take().context("missing Git output pipe")?;
        let result = read(&mut stdout);
        if !matches!(result, Ok((_, false))) {
            drop(child.kill());
        }
        let status = child.wait()?;
        let (value, stopped) = result?;
        ensure!(stopped || status.success(), "git diff failed ({status})");
        Ok(value)
    }
}

impl Diff {
    fn bounded(bytes: &[u8], limit: usize) -> Self {
        let mut text = String::from_utf8_lossy(bytes).into_owned();
        let truncated = bytes.len() > limit || text.len() > limit;
        text.truncate(text.floor_char_boundary(limit));
        Self { text, truncated }
    }
}
