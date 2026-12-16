//! What is wrong, and how to fix it.

use crate::bindings::Finding;

/// What a rule found, or what is wrong with how the spec has it.
pub type Result<T = Vec<Finding>> = std::result::Result<T, String>;

/// Where the spec is, as a finding in it says.
const SPEC: &str = "arch/arch.spec";

impl Finding {
    /// Something wrong at `path`: a file, or a directory.
    #[must_use]
    pub fn new(path: &str, line: impl Into<Option<u32>>, message: impl Into<String>) -> Self {
        Self { path: path.to_owned(), line: line.into(), message: message.into(), hint: None }
    }

    /// Something wrong with what the spec says.
    #[must_use]
    pub fn of_spec(message: impl Into<String>) -> Self {
        Self::new(SPEC, None, message)
    }

    /// That the spec looks at the paths `glob`, and nothing is there: it would pass whatever the
    /// code is.
    #[must_use]
    pub fn nowhere(glob: &str) -> Self {
        Self::of_spec(format!("no code is in `{glob}`")).hint("fix the path, or remove it")
    }

    /// That what is at `path` is where only what is `allowed` may be.
    #[must_use]
    pub fn stray(path: &str, allowed: &[String]) -> Self {
        let hint = format!("what may be here: {}", allowed.join(", "));
        Self::new(path, None, "does not belong here").hint(hint)
    }

    /// That a formatter would write the file at `path` otherwise; `command` has it do so.
    #[must_use]
    pub fn unformatted(path: &str, command: impl Into<String>) -> Self {
        Self::new(path, None, "is not formatted").hint(command)
    }

    /// The same, and how to fix it.
    #[must_use]
    pub fn hint(self, hint: impl Into<String>) -> Self {
        self.hinted(Some(hint.into()))
    }

    /// The same, and how to fix it when the spec says.
    #[must_use]
    pub fn hinted(self, hint: Option<String>) -> Self {
        Self { hint, ..self }
    }
}
