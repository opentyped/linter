use std::fmt;

use crate::{Name, Reference, Target};

/// Globs of names, as a spec writes them, matched as words are: `*` is any text, `|` either side of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pattern(Vec<String>);

impl Pattern {
    /// Whether it has no glob.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The first of its globs that `name` is.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&str> {
        self.0.iter().map(String::as_str).find(|glob| word::matches(glob, name))
    }

    /// The first of its globs that names `reference`: what it is or is in, the package it leads to, or what
    /// it stands for, taken as from outside. Nothing names what the project declares itself.
    #[must_use]
    pub fn naming(&self, reference: &Reference) -> Option<&str> {
        if reference.is_own() {
            return None;
        }
        let outside = !reference.target.in_project();
        let names = |glob: &str| {
            leads(glob, &reference.name, &reference.target, outside)
                || reference
                    .origins
                    .iter()
                    .any(|origin| leads(glob, &origin.name, &origin.target, true))
        };
        self.0.iter().map(String::as_str).find(|glob| names(glob))
    }
}

/// Whether `glob` names what `name` is or is in, the package `target` is, or, where it is `outside` the
/// project, some of all that `name` opens.
fn leads(glob: &str, name: &Name, target: &Target, outside: bool) -> bool {
    let package = target.package().is_some_and(|package| word::matches(glob, package));
    name.is(glob) || package || outside && name.opens(glob)
}

/// Its globs, as written, joined by ", ".
impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0.join(", "))
    }
}

impl From<Vec<String>> for Pattern {
    fn from(globs: Vec<String>) -> Self {
        Self(globs)
    }
}
