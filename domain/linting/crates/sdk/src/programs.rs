//! The programs a rule runs.

mod command;
mod root;
mod run;

pub use command::Command;
use root::Root;
pub use run::Run;

use crate::{Refusal, bindings::opentyped::linter::process};

/// The programs the spec lets a rule run, which the linter runs for it.
#[derive(Clone, Debug)]
pub struct Programs {
    root: Root,
}

impl Programs {
    /// Those of this run, as the linter tells where the repository is.
    pub(crate) fn told() -> Self {
        Self { root: Root::from(process::root()) }
    }

    /// Runs `command`, when the spec lets this rule.
    ///
    /// # Errors
    ///
    /// When it does not, or the program does not start.
    pub fn run(&self, command: Command) -> Result<Run, Refusal> {
        let output = process::run(command.program(), command.args(), command.directory().text())?;
        Ok(Run::new(command, output, self.root.clone()))
    }
}
