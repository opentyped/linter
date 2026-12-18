//! A name written in a file, and where it leads.

mod name;
mod named;
mod origin;
mod origins;
mod pattern;
mod target;

use std::fmt;

pub use name::Name;
pub use named::Named;
pub use origin::Origin;
pub use origins::Origins;
pub use pattern::Pattern;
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
    fn is_own(&self) -> bool {
        matches!(self.target, Target::File(_)) && self.name.prefixes().count() == 1
    }

    /// The packages from outside it is of: those of what it stands for, then its own.
    pub fn packages(&self) -> impl Iterator<Item = &str> {
        self.origins.packages().chain(self.target.package())
    }
}

/// A glob names what it is or is in, the package it leads to, or what it stands for, taken as from outside.
/// Nothing names what the project declares itself.
impl Named for Reference {
    fn is_named(&self, glob: &str) -> bool {
        if self.is_own() {
            return false;
        }
        let outside = !self.target.in_project();
        leads(glob, &self.name, &self.target, outside)
            || self.origins.iter().any(|origin| leads(glob, &origin.name, &origin.target, true))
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

/// Whether `glob` names what `name` is or is in, the package `target` is, or, where it is `outside` the
/// project, some of all that `name` opens.
fn leads(glob: &str, name: &Name, target: &Target, outside: bool) -> bool {
    let package = target.package().is_some_and(|package| word::matches(glob, package));
    name.is(glob) || package || outside && name.opens(glob)
}
