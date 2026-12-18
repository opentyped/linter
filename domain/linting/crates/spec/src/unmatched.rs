use crate::{chain::Chain, glob::Glob};

/// A path of a layer that claims no file.
#[derive(Clone, Debug)]
pub struct Unmatched<'a> {
    /// The layer.
    pub layer: Chain,
    /// Its path.
    pub glob: &'a Glob,
}
