use super::{chain::Chain, level::Level};
use crate::{name::Name, path::Path};

/// An instance of a layer that a file is in: the directory or file a path of the layer matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    /// The layers around the layer, the outermost first.
    pub around: Chain,
    /// The layer's own name.
    pub layer: Name,
    /// The instance, from the root. One that is one with the directory of its stem is its stem.
    pub path: Path,
    /// A pattern picked this instance. Literal paths all belong to one named unit.
    pub wildcard: bool,
    /// How general the layer is.
    pub level: Option<Level>,
}

impl Instance {
    /// The chain of its layer: those around it, then it.
    #[must_use]
    pub fn chain(&self) -> Chain {
        self.around.plus(&self.layer)
    }
}
