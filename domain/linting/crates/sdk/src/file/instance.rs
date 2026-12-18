use crate::{
    Layer, Path,
    contract::opentyped::linter::files::{self, Level},
};

/// An instance of a layer that a file is in: the directory or file the layer's path matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    /// The layer, named from the top: `runtime/host`.
    pub layer: Layer,
    /// The instance. A file its language joins with the directory of its name, `a.rs` with `a/`, is written
    /// without its extension: `src/a`.
    pub path: Path,
    /// How general it is, as the spec or a layer around it says.
    pub level: Option<Level>,
}

impl Instance {
    /// The one the linter tells, of a layer inside `around`.
    pub(crate) fn told(around: &Layer, instance: files::Instance) -> Self {
        let files::Instance { layer, path, level } = instance;
        Self { layer: around.join(&layer), path: Path::from(path), level }
    }
}
