//! A [`Package`] and a [`Workspace`] as they are sent.

use super::bindings::opentyped::packages::manifests as wit;
use crate::{
    Called, Dependency, Entry, Linking, Offer, Offers, Package, Parent, Pattern, Purpose, Reach,
    Replacement, Source, Stated, Visibility, Workspace,
};

impl From<Package> for wit::Manifest {
    fn from(package: Package) -> Self {
        Self {
            name: package.name,
            version: package.version.into(),
            called: package.called,
            parent: package.inherits.map_or(wit::Parent::None, Into::into),
            workspace: package.workspace.map(Into::into),
            roots: package.layout.roots.into_iter().map(Into::into).collect(),
            programs: package.layout.programs.into_iter().map(Into::into).collect(),
            entries: package.layout.entries.into_iter().map(Into::into).collect(),
            dependencies: package.dependencies.into_iter().map(Into::into).collect(),
            reach: package.visibility.into(),
            instead: package.replacements.into_iter().map(Into::into).collect(),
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
            instead: workspace.replacements.into_iter().map(Into::into).collect(),
            joint: workspace.reach == Reach::Shared,
        }
    }
}

impl From<Offer> for wit::Offer {
    fn from(offer: Offer) -> Self {
        Self { name: offer.name, what: offer.dependency.into() }
    }
}

impl From<Replacement> for wit::Replacement {
    fn from(replacement: Replacement) -> Self {
        Self {
            of: replacement.version.into(),
            fitting: replacement.when_fits,
            by: replacement.by.into(),
        }
    }
}

impl From<Dependency> for wit::Dependency {
    fn from(dependency: Dependency) -> Self {
        let (called, renamed) = match dependency.called {
            Called::Package(name) => (Some(name), false),
            Called::Renamed(name) => (Some(name), true),
            Called::Unnamed => (None, false),
        };
        Self {
            called,
            renamed,
            package: dependency.package,
            version: dependency.requirement.into(),
            purpose: dependency.purpose.map(Into::into),
            optional: dependency.optional,
            source: dependency.source.into(),
            // Who reads all manifests fills it in.
            inherited: None,
            line: dependency.line.into(),
        }
    }
}

impl<T: AsRef<str>> From<Stated<T>> for wit::Version {
    fn from(stated: Stated<T>) -> Self {
        match stated {
            Stated::Unsaid => Self::Unsaid,
            Stated::Unknown => Self::Unknown,
            Stated::Said(text) => Self::Is(text.as_ref().to_owned()),
        }
    }
}

impl From<Purpose> for wit::Purpose {
    fn from(purpose: Purpose) -> Self {
        match purpose {
            Purpose::Use => Self::Use,
            Purpose::Build => Self::Build,
            Purpose::Peer => Self::Peer,
            Purpose::Development => Self::Development,
            Purpose::Indirect => Self::Indirect,
        }
    }
}

impl From<Source> for wit::Source {
    fn from(source: Source) -> Self {
        match source {
            Source::Registry => Self::Registry,
            Source::Member => Self::Project,
            Source::Linked => Self::Together,
            Source::Local(path) => Self::Directory(path.into()),
            Source::Address(address) => Self::Address(address),
            Source::Inherited(name) => Self::Inherited(name),
        }
    }
}

impl From<Parent> for wit::Parent {
    fn from(parent: Parent) -> Self {
        match parent {
            Parent::Nearest => Self::Nearest,
            Parent::At { path, name, version } => Self::At(wit::Place {
                path: path.into(),
                name,
                version: version.map(|version| version.as_ref().to_owned()),
            }),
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
