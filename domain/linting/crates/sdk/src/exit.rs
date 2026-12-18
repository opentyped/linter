use crate::{Command, Finding, Path, Root, bindings::opentyped::linter::process::Output};

/// How a program that ran ended, and what it printed.
#[derive(Clone, Debug)]
pub struct Exit {
    /// What ran.
    pub command: Command,
    /// What it ended with: 0 is well.
    pub status: i32,
    /// What it printed.
    pub printed: String,
    /// What it complained of.
    pub complained: String,
    root: Root,
}

impl Exit {
    /// How `command` ended, as the linter tells it, read against `root`.
    pub(crate) fn new(command: Command, output: Output, root: Root) -> Self {
        let Output { status, stdout: printed, stderr: complained } = output;
        Self { command, status, printed, complained, root }
    }

    /// Whether it failed.
    #[must_use]
    pub const fn failed(&self) -> bool {
        self.status != 0
    }

    /// `printed`, a path it printed, from the root.
    #[must_use]
    pub fn locate(&self, printed: &str) -> Path {
        self.root.locate(printed, self.command.directory())
    }

    /// That `said` did not work: what it was to find is not known, so it must not pass.
    #[must_use]
    pub fn failure(&self, said: &str) -> Finding {
        const ENOUGH: usize = 20;
        let told = if self.complained.trim().is_empty() { &self.printed } else { &self.complained };
        let told = told.trim().lines().take(ENOUGH).collect::<Vec<_>>().join("\n");
        let message = format!("`{said}` ended with status {}:\n{told}", self.status);
        Finding::at(self.command.directory(), None, message)
    }
}
