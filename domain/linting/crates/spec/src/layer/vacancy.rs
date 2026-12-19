use path::Glob;

use super::chain::Chain;

/// A path of a layer where no file is: one that claims none.
#[derive(Clone, Debug)]
pub struct Vacancy<'a> {
    /// The layer.
    pub layer: Chain,
    /// Its path.
    pub glob: &'a Glob,
}
