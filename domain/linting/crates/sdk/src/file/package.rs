use crate::{Path, bindings::opentyped::linter::packages};

/// The package a path is in: what the nearest manifest of its language above it makes of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    /// That manifest.
    pub manifest: Path,
    /// Whether the manifest says, of every dependency, the name code uses for it. Where it does not, which one
    /// a name in code is of is not known.
    pub called_so: bool,
}

impl From<packages::Package> for Package {
    fn from(package: packages::Package) -> Self {
        Self { manifest: Path::from(package.manifest), called_so: package.called_so }
    }
}
