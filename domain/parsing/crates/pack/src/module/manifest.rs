//! A [`Package`] and a [`Workspace`] as they are sent.

use super::bindings::opentyped::packages::manifests as wit;
use crate::{
    Entry, Linking, Offer, Offers, Package, Parent, Pattern, Reach, Visibility, Workspace,
};

impl From<Package> for wit::Manifest {
    fn from(package: Package) -> Self {
        Self {
            name: package.name,
            version: package.version,
            called: package.called,
            parent: package.inherits.map_or(wit::Parent::None, Into::into),
            workspace: package.workspace.map(Into::into),
            roots: package.layout.roots.into_iter().map(Into::into).collect(),
            programs: package.layout.programs.into_iter().map(Into::into).collect(),
            entries: package.layout.entries.into_iter().map(Into::into).collect(),
            dependencies: package.dependencies,
            reach: package.visibility.into(),
            instead: package.replacements,
        }
    }
}

impl From<Workspace> for wit::Workspace {
    fn from(workspace: Workspace) -> Self {
        let (offers, whole) = match workspace.offers {
            Offers::Known(offers) => (offers, true),
            Offers::Partial(offers) => (offers, false),
        };
        // Its own directory is `.`, and one that leaves out has `!` before it.
        let root = workspace.members.root.then(|| ".".to_owned());
        let patterns = workspace.members.patterns.into_iter().map(|pattern| match pattern {
            Pattern::Include(glob) => glob,
            Pattern::Exclude(glob) => format!("!{glob}"),
        });
        Self {
            packages: root.into_iter().chain(patterns).collect(),
            links: match workspace.linking {
                Linking::WhenFits => Some(true),
                Linking::Never => Some(false),
                Linking::Unknown => None,
            },
            offers: offers.into_iter().map(Into::into).collect(),
            whole,
            instead: workspace.replacements,
            joint: workspace.reach == Reach::Shared,
        }
    }
}

impl From<Offer> for wit::Offer {
    fn from(offer: Offer) -> Self {
        Self { name: offer.name, what: offer.dependency }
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

impl From<Visibility> for wit::Reach {
    fn from(visibility: Visibility) -> Self {
        match visibility {
            Visibility::Declared => Self::Needed,
            Visibility::Transitive => Self::Through,
            Visibility::Workspace => Self::Together,
            Visibility::Installed => Self::Around,
        }
    }
}
