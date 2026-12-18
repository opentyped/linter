//! What a file names.

use super::{Include, Renumber};
use crate::{Import, Reference};

/// What a file names, not looked up yet.
#[derive(Clone, Debug, Default)]
pub struct Names {
    /// What its code names, in the order it is written.
    pub references: Vec<Reference>,
    /// What it imports, in the order its language's query captures it.
    pub imports: Vec<Import>,
    /// The files it names by their path.
    pub includes: Vec<Include>,
}

impl Renumber for Names {
    fn after(self, first: u32) -> Self {
        Self {
            references: self.references.after(first),
            imports: self.imports.after(first),
            includes: self.includes.after(first),
        }
    }
}
