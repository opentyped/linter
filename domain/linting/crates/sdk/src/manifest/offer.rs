use crate::{Dependency, Path, contract::opentyped::linter::packages};

/// A dependency a workspace around a manifest has for it to inherit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The file of the workspace that says so.
    pub workspace: Path,
    /// What the workspace calls it.
    pub name: String,
    /// What is offered.
    pub dependency: Dependency,
}

impl From<(String, packages::Offer)> for Offer {
    fn from((workspace, offer): (String, packages::Offer)) -> Self {
        Self { workspace: Path::from(workspace), name: offer.name, dependency: offer.what.into() }
    }
}
