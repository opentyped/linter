//! What a program that a rule ran came to.

use crate::bindings::{Finding, opentyped::linter::process};

/// What it printed, and how it ended.
#[derive(Debug)]
pub struct Output {
    /// Where it ran, from the root.
    pub(crate) directory: String,
    /// What it ended with: 0 is well.
    pub status: i32,
    /// What it printed.
    pub stdout: String,
    /// What it complained of.
    pub stderr: String,
}

impl Output {
    /// `path`, as the program printed it, from the repository's root.
    #[must_use]
    pub fn path(&self, path: &str) -> String {
        if !path.starts_with('/') && !self.directory.is_empty() {
            return format!("{}/{path}", self.directory);
        }
        let root = process::root();
        let inside = path.strip_prefix(&root).and_then(|path| path.strip_prefix('/'));
        inside.unwrap_or(path).to_owned()
    }

    /// That `command` did not work: what it was to find is not known, so it must not pass.
    #[must_use]
    pub fn failed(&self, command: &str) -> Finding {
        const ENOUGH: usize = 20;
        let said = if self.stderr.trim().is_empty() { &self.stdout } else { &self.stderr };
        let said = said.trim().lines().take(ENOUGH).collect::<Vec<_>>().join("\n");
        let message = format!("`{command}` ended with status {}:\n{said}", self.status);
        Finding::new(&self.directory, None, message)
    }
}
