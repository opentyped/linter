//! What a file links to: what it names, imports and includes.

use super::{Include, Renumber};
use crate::{Import, Reference};

/// What a file links to, not looked up yet: what its code names, what it imports and the files it
/// includes.
#[derive(Clone, Debug, Default)]
pub struct Links {
    /// What its code names, in the order it is written.
    pub references: Vec<Reference>,
    /// What it imports, in the order its language's query captures it.
    pub imports: Vec<Import>,
    /// The files it names by their path.
    pub includes: Vec<Include>,
}

impl Renumber for Links {
    fn after(self, first: u32) -> Self {
        Self {
            references: self.references.after(first),
            imports: self.imports.after(first),
            includes: self.includes.after(first),
        }
    }
}
