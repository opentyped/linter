//! The programs a rule runs.

mod command;
mod root;
mod run;

pub use command::Command;
use root::Root;
pub use run::Run;

use std::sync::OnceLock;

use crate::{Refusal, contract::process};

/// The programs the spec lets a rule run, which the linter runs for it.
#[derive(Clone, Debug)]
pub struct Programs {
    root: OnceLock<Root>,
}

impl Programs {
    pub(crate) fn new() -> Self {
        Self { root: OnceLock::new() }
    }

    /// Runs `command`, when the spec lets this rule.
    ///
    /// # Errors
    ///
    /// When it does not, or the program does not start.
    pub fn run(&self, command: Command) -> Result<Run, Refusal> {
        let output = process::run(command.program(), command.args(), command.directory().text())?;
        let root = self.root.get_or_init(|| Root::from(process::root()));
        Ok(Run::new(command, output, root.clone()))
    }
}
