use std::fmt;

use crate::{Line, Path, contract};

/// One thing a rule found wrong, and how to fix it when that is known. What several rules say alike of a path
/// is one of its constructors, so that no rule spells it itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    location: Location,
    message: String,
    hint: Option<String>,
}

/// Where a finding is.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Location {
    /// The spec itself: the linter gives it the line that asked.
    Spec,
    /// A file or a directory, and the line when it is about one.
    At(Path, Option<Line>),
}

impl Finding {
    /// Something wrong at `path`, a file or a directory, on `line` when it is about one.
    #[must_use]
    pub fn at(path: &Path, line: impl Into<Option<Line>>, message: impl Into<String>) -> Self {
        let location = Location::At(path.clone(), line.into());
        Self { location, message: message.into(), hint: None }
    }

    /// Something wrong with what the spec says.
    #[must_use]
    pub fn of_spec(message: impl Into<String>) -> Self {
        Self { location: Location::Spec, message: message.into(), hint: None }
    }

    /// That the spec looks at the paths `glob`, and nothing is there: it would pass whatever the code is.
    #[must_use]
    pub fn unmatched(glob: &str) -> Self {
        Self::of_spec(format!("no code is in `{glob}`")).hint("fix the path, or remove it")
    }

    /// That what is at `path` is where only what is `allowed` may be.
    #[must_use]
    pub fn stray(path: &Path, allowed: impl fmt::Display) -> Self {
        Self::at(path, None, "does not belong here").hint(format!("what may be here: {allowed}"))
    }

    /// That a formatter would write the file at `path` otherwise; `command` has it do so.
    #[must_use]
    pub fn unformatted(path: &Path, command: impl Into<String>) -> Self {
        Self::at(path, None, "is not formatted").hint(command)
    }

    /// The same, and how to fix it.
    #[must_use]
    pub fn hint(self, hint: impl Into<String>) -> Self {
        self.hinted(Some(hint.into()))
    }

    /// The same, and how to fix it when there is a hint.
    #[must_use]
    pub fn hinted(self, hint: Option<String>) -> Self {
        Self { hint, ..self }
    }
}

impl From<Finding> for contract::Finding {
    fn from(finding: Finding) -> Self {
        let (path, line) = match finding.location {
            Location::Spec => (SPEC.to_owned(), None),
            Location::At(path, line) => (path.text().to_owned(), line.map(u32::from)),
        };
        Self { path, line, message: finding.message, hint: finding.hint }
    }
}

/// Where the linter has the spec, as `spec::Spec::FILE` says: a rule's module cannot take that crate.
const SPEC: &str = "arch/arch.spec";
