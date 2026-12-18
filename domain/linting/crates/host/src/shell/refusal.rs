use std::{
    fmt::{self, Display, Formatter},
    io,
};

/// Why a command a rule asks for does not run. The rule is told, and decides what to do.
#[derive(Debug)]
pub(crate) enum Refusal {
    /// The spec does not let the rule run these words.
    NotLet(String),
    /// A directory or a program is outside the repository.
    Outside(String),
    /// No program of the repository is at that path, in the directory or above it.
    NotFound(String),
    /// The program did not start.
    NotStarted(String, io::Error),
}

impl Display for Refusal {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::NotLet(words) => write!(f, "the spec does not let this rule run `{words}`"),
            Self::Outside(path) => write!(f, "`{path}` is not in the repository"),
            Self::NotFound(program) => {
                write!(f, "there is no `{program}` in or above the directory")
            }
            Self::NotStarted(program, error) => write!(f, "running `{program}`: {error}"),
        }
    }
}
