//! A [`Package`] as it is sent.

use super::bindings::opentyped::packages::manifests as wit;
use crate::{Entry, Package, Parent};

impl From<Package> for wit::Manifest {
    fn from(package: Package) -> Self {
        Self {
            name: package.name,
            version: package.version,
            called: package.called,
            parent: package.inherits.map_or(wit::Parent::None, Into::into),
            workspace: package.workspace,
            roots: package.layout.roots.into_iter().map(Into::into).collect(),
            programs: package.layout.programs.into_iter().map(Into::into).collect(),
            entries: package.layout.entries.into_iter().map(Into::into).collect(),
            dependencies: package.dependencies,
            visibility: package.visibility,
            instead: package.replacements,
        }
    }
}

impl From<Parent> for wit::Parent {
    fn from(parent: Parent) -> Self {
        match parent {
            Parent::Nearest => Self::Nearest,
            Parent::At { path, name, version } => {
                Self::At(wit::Place { path: path.into(), name, version })
            }
            Parent::Elsewhere => Self::Elsewhere,
        }
    }
}

impl From<Entry> for wit::Entry {
    fn from(entry: Entry) -> Self {
        Self { name: entry.name, path: entry.path.into() }
    }
}
