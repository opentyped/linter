//! A name written in a file, and where it leads.

mod origin;
mod origins;
mod resolution;
mod target;

use std::fmt;

pub use origin::Origin;
pub use origins::Origins;
pub use resolution::Resolution;
pub use target::Target;

use crate::{Line, Name, Path, contract::code, name::Bearer};

// stopslop:allow twins -- the graph's reference and a rule's, the two ends of rule.wit: a rule runs as WASM and cannot take graph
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
    fn is_own(&self) -> bool {
        matches!(self.target, Target::File(_)) && self.name.prefixes().count() == 1
    }

    /// The packages from outside it is of: those of what it stands for, then its own.
    pub fn packages(&self) -> impl Iterator<Item = &str> {
        self.origins.packages().chain(self.target.package())
    }
}

/// A glob names what it is or is in, the package it leads to, some of all it opens when that is outside the
/// project, or what it stands for. Nothing names what the project declares itself.
impl Bearer for Reference {
    fn is_named(&self, glob: &str) -> bool {
        let opens = !self.target.in_project() && self.name.opens(glob);
        let named = self.name.is_named(glob) || self.target.is_named(glob) || opens;
        !self.is_own() && (named || self.origins.iter().any(|origin| origin.is_named(glob)))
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
