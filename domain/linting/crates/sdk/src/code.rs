//! What a file in a language declares, names and is made of.

mod languages;
mod node;
mod nodes;

pub use languages::Languages;
pub use node::Node;
pub use nodes::Nodes;

pub use crate::bindings::opentyped::linter::code::Shape;
use crate::{
    Declaration, Path, Reference, Refusal,
    bindings::opentyped::linter::code::{self, Kind},
};

/// One file as the linter reads its language, test code left out. A file in no language has nothing of it.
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

    /// Its code, in its order.
    #[must_use]
    pub fn nodes(&self) -> Nodes {
        code::pieces(self.path.text()).into_iter().map(Node::from).collect()
    }

    /// The names written in it.
    #[must_use]
    pub fn references(&self) -> Vec<Reference> {
        code::references(self.path.text()).into_iter().map(Reference::from).collect()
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
