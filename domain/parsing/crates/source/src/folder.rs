//! Where a repository is, and where in it one is.

use std::{
    fs,
    path::{Component, PathBuf},
};

use anyhow::{Context as _, Result, ensure};
use lang::Span;

/// The directory of a repository, and the one in it paths are from.
#[derive(Clone, Debug)]
pub struct Folder {
    /// Where it is.
    pub root: PathBuf,
    /// Where who asks is.
    pub directory: PathBuf,
}

impl Folder {
    /// The path from the root of what is at `path`, as written where this was opened from.
    ///
    /// # Errors
    ///
    /// When that is not in the repository.
    pub fn path(&self, path: &str) -> Result<String> {
        let mut full = PathBuf::new();
        for part in self.directory.join(path).components() {
            match part {
                Component::ParentDir => drop(full.pop()),
                Component::CurDir => {}
                _ => full.push(part),
            }
        }
        let inside = full.strip_prefix(&self.root);
        let inside = inside.with_context(|| format!("{path} is not in {}", self.root.display()))?;
        Ok(inside.to_str().with_context(|| format!("{path} is not UTF-8"))?.to_owned())
    }

    /// The same, of something that is there.
    ///
    /// # Errors
    ///
    /// When it is not.
    pub fn existing(&self, path: &str) -> Result<String> {
        let inside = self.path(path)?;
        ensure!(self.root.join(&inside).exists(), "there is no {path}");
        Ok(inside)
    }

    /// What is in the file at `path`, from the root.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn text(&self, path: &str) -> Result<String> {
        fs::read_to_string(self.root.join(path)).with_context(|| path.to_owned())
    }

    /// What is on the lines of `span` in the file at `path`.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn code(&self, path: &str, span: Span) -> Result<String> {
        self.lines(path, (span.first, span.last))
    }

    /// What is on the lines from the first to the last of `lines` in the file at `path`.
    ///
    /// # Errors
    ///
    /// When that cannot be read.
    pub fn lines(&self, path: &str, lines: (u32, u32)) -> Result<String> {
        let text = fs::read(self.root.join(path)).with_context(|| path.to_owned())?;
        let text = String::from_utf8_lossy(&text);
        let before = lines.0.saturating_sub(1) as usize;
        let lines = text.lines().skip(before).take(lines.1 as usize - before);
        Ok(lines.collect::<Vec<_>>().join("\n"))
    }
}
