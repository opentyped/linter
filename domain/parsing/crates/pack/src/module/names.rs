//! A [`Mapping`] as it is sent.

use super::bindings::opentyped::packages::aliases as wit;
use crate::{Alias, Coverage, Location, Mapping, Reference};

impl From<Mapping> for wit::Aliasing {
    fn from(mapping: Mapping) -> Self {
        Self {
            extends: mapping.extends.into_iter().map(Into::into).collect(),
            refers: mapping.references.into_iter().map(Into::into).collect(),
            base: mapping.base.map(Into::into),
            names: mapping.aliases.map(|all| all.into_iter().map(Into::into).collect()),
            covers: mapping.coverage.into(),
        }
    }
}

impl From<Alias> for wit::Alias {
    fn from(alias: Alias) -> Self {
        Self { name: alias.name, paths: alias.targets.into_iter().map(Into::into).collect() }
    }
}

impl From<Location> for wit::Spot {
    fn from(location: Location) -> Self {
        match location {
            Location::File(path) => Self { path: path.into(), asker: false },
            Location::Asker(path) => Self { path: path.into(), asker: true },
        }
    }
}

impl From<Reference> for wit::Other {
    fn from(reference: Reference) -> Self {
        match reference {
            Reference::Beside(paths) => Self::Beside(paths.into_iter().map(Into::into).collect()),
            Reference::Package(paths) => Self::Packaged(paths),
        }
    }
}

impl From<Coverage> for wit::Covers {
    fn from(coverage: Coverage) -> Self {
        let each =
            |all: Option<Vec<Location>>| all.map(|all| all.into_iter().map(Into::into).collect());
        Self {
            files: each(coverage.files),
            include: each(coverage.include),
            exclude: each(coverage.exclude),
        }
    }
}
