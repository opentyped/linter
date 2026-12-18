mod name;
mod origin;
mod origins;
mod target;

use std::fmt;

pub use name::Name;
pub use origin::Origin;
pub use origins::Origins;
pub use target::Target;

use crate::{Line, Path, bindings::opentyped::linter::code};

/// A name written in a file, that means something declared elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// The line it is on.
    pub line: Line,
    /// What is named: an alias is replaced by what it is an alias of.
    pub name: Name,
    /// What it stands for outside the project, where a file of it only passes that on.
    pub origins: Origins,
    /// Where it leads.
    pub target: Target,
    /// The file that declares what it means, when that is known: past what `target` passes on.
    pub declared: Option<Path>,
    /// Whether an import says it, and not the code after it.
    pub imported: bool,
}

impl Reference {
    /// Whether it is of something the project declares, by its name alone: an `exec` declared here is not
    /// the `exec` a spec denies.
    #[must_use]
    pub(crate) fn is_own(&self) -> bool {
        matches!(self.target, Target::File(_)) && self.name.prefixes().count() == 1
    }

    /// The packages from outside it is of: those of what it stands for, then its own.
    pub fn packages(&self) -> impl Iterator<Item = &str> {
        self.origins.packages().chain(self.target.package())
    }
}

/// What it names, for a message: with what that is, when the project only passes it on.
impl fmt::Display for Reference {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "`{}`", self.name)?;
        if !self.origins.is_empty() {
            write!(f, ", which is {}", self.origins)?;
        }
        Ok(())
    }
}

impl From<code::Reference> for Reference {
    fn from(told: code::Reference) -> Self {
        Self {
            line: Line::from(told.line),
            name: told.name.into(),
            origins: told.origins.into_iter().map(Origin::from).collect(),
            target: told.target.into(),
            declared: told.declared.map(Path::from),
            imported: told.imported,
        }
    }
}
