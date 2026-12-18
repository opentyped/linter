use super::{Name, Target};
use crate::bindings::opentyped::linter::code;

/// What a name of the project stands for, where a file of it only passes on what is outside, as `pub use
/// std::process::Command` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    /// Its name, as written where it is passed on.
    pub name: Name,
    /// Where that leads.
    pub target: Target,
}

impl From<code::Origin> for Origin {
    fn from(origin: code::Origin) -> Self {
        Self { name: origin.name.into(), target: origin.target.into() }
    }
}
