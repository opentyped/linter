use crate::{glob::Glob, layer::Layer};

/// A path of a layer where no file is: one that claims none.
#[derive(Clone, Copy, Debug)]
pub struct Vacancy<'a> {
    /// The layer.
    pub layer: &'a Layer,
    /// Its path.
    pub glob: &'a Glob,
}
