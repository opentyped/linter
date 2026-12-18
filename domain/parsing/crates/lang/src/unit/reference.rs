//! A name a file uses.

use super::{DeclarationId, Numbered, Sought, Start};
use crate::{Path, Point};

/// One place where a name is used.
#[derive(Clone, Debug)]
pub struct Reference {
    /// The declaration it is in.
    pub declaration: DeclarationId,
    /// Where it starts.
    pub point: Point,
    /// What is named.
    pub path: Path,
    /// What it is looked for as.
    pub sought: Sought,
    /// Where looking it up starts.
    pub start: Start,
    /// Of how many others it is, where that tells it from one of the same name.
    pub arity: Option<usize>,
}

impl Numbered for Reference {
    fn after(self, first: u32) -> Self {
        Self { declaration: self.declaration.after(first), ..self }
    }
}
