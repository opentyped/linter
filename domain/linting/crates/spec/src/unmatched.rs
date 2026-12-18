use crate::{chain::Chain, pattern::Pattern};

/// A path of a layer that claims no file.
#[derive(Clone, Debug)]
pub struct Unmatched<'a> {
    /// The layer.
    pub layer: Chain,
    /// Its path.
    pub pattern: &'a Pattern,
}
