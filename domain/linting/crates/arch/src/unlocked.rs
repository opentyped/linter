use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

/// Why a spec is not locked to its very text: checking it waits for `linter lock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unlocked {
    /// There is no `arch/arch.lock`.
    Missing,
    /// The lock is of another text: the spec changed since.
    Changed,
}

/// What who asks is told, with what to do.
impl Display for Unlocked {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Missing => "there is no arch.lock: run `linter lock`",
            Self::Changed => {
                "arch.spec changed since it was locked: run `linter lock` if it is meant"
            }
        })
    }
}

/// It stops a check.
impl Error for Unlocked {}
