use config::Level;

use crate::{Path, bindings::opentyped::linter::files};

/// An instance of a layer that a path is in: the directory or file the layer's path matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    /// The layer's own name.
    pub layer: String,
    /// The instance. A file that its language has be one with the directory of its name is without what it
    /// ends in.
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

#[cfg(test)]
mod tests {
    use config::Level;

    use super::Instance;
    use crate::bindings::opentyped::linter::files;

    #[test]
    fn a_level_is_the_one_of_its_name() {
        let told = [
            (files::Level::Std, Level::Std),
            (files::Level::External, Level::External),
            (files::Level::Domain, Level::Domain),
            (files::Level::Entrypoint, Level::Entrypoint),
        ];
        for (level, own) in told {
            let place =
                files::Place { layer: "a".into(), instance: "a".into(), level: Some(level) };
            assert_eq!(Instance::from(place).level, Some(own));
        }
        assert_eq!(Level::Entrypoint.to_string(), "entrypoint");
    }
}
