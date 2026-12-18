use config::Level;

use crate::{Path, bindings::opentyped::linter::files};

/// An instance of a layer that a path is in: the directory or file the layer's path matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    /// The layer's own name.
    pub layer: String,
    /// The instance. A file its language joins with the directory of its name, `a.rs` with `a/`, is written
    /// without its extension: `src/a`.
    pub path: Path,
    /// How general it is, as the spec or a layer around it says.
    pub level: Option<Level>,
}

impl From<files::Place> for Instance {
    fn from(place: files::Place) -> Self {
        let level = place.level.map(|level| match level {
            files::Level::Std => Level::Std,
            files::Level::External => Level::External,
            files::Level::Domain => Level::Domain,
            files::Level::Entrypoint => Level::Entrypoint,
        });
        Self { layer: place.layer, path: Path::from(place.instance), level }
    }
}
