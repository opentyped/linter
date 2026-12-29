//! What a file in a language declares, names and is made of.

mod piece;
mod pieces;

pub use piece::Piece;
pub use pieces::Pieces;

pub use crate::contract::code::Shape;
use crate::{
    Declaration, Path, Reference, Refusal,
    contract::code::{self, Kind},
};

/// One file as Stopslop reads its language, test code left out. A file in no language has nothing of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    path: Path,
}

impl Code {
    /// The file at `path`.
    pub(crate) fn new(path: &Path) -> Self {
        Self { path: path.clone() }
    }

    /// What it declares, itself first, in its order.
    #[must_use]
    pub fn declarations(&self) -> Vec<Declaration> {
        code::declarations(self.path.text()).into_iter().map(Declaration::from).collect()
    }

    /// Its pieces of code, in their order.
    #[must_use]
    pub fn pieces(&self) -> Pieces {
        code::pieces(self.path.text()).into_iter().map(Piece::from).collect()
    }

    /// The names written in it.
    #[must_use]
    pub fn references(&self) -> Vec<Reference> {
        code::references(self.path.text()).into_iter().map(Reference::from).collect()
    }

    /// References with their positions for attaching to a finding in this file.
    pub fn sites(&self) -> impl Iterator<Item = (u32, Reference)> {
        (0..).zip(self.references())
    }

    /// Nothing, when its language says each declaration of `kind` there is by its syntax alone. Where it does
    /// not, none found is not none there.
    ///
    /// # Errors
    ///
    /// With what to tell who asked for a count of them.
    pub fn says_each(&self, kind: Kind) -> Result<(), Refusal> {
        if code::tells(self.path.text(), kind) {
            return Ok(());
        }
        let path = &self.path;
        Err(format!("the language of {path} does not say each {kind} there is: give a `path`")
            .into())
    }
}
