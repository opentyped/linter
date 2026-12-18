use super::{Name, Target};
use crate::{contract::opentyped::linter::code, pattern::Subject};

/// What a name of the project stands for, where a file of it only passes on what is outside, as `pub use
/// std::process::Command` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    /// Its name, as written where it is passed on.
    pub name: Name,
    /// Where that leads.
    pub target: Target,
}

/// A glob names what it is or is in, the package it leads to, or some of all it opens: it is outside the
/// project.
impl Subject for Origin {
    fn is_named(&self, glob: &str) -> bool {
        self.name.is_named(glob) || self.target.is_named(glob) || self.name.opens(glob)
    }
}

impl From<code::Origin> for Origin {
    fn from(origin: code::Origin) -> Self {
        Self { name: origin.name.into(), target: origin.target.into() }
    }
}
