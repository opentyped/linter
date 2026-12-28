//! What a pack answers, as `package.wit` says it: its records, the worlds it is asked through, and
//! what the crate asks of its records: a manifest's paths made from the root, a name's text, whether
//! a version fits, a workspace's offers.

use std::slice;

use relative_path::RelativePath;

pub(crate) use aliaser::opentyped::packages::aliases;
pub(crate) use packager::opentyped::packages::manifests;

use self::manifests::{Dependency, Fit, Manifest, Name, Offer, Offers, Source};

/// What each name a module imports of the contract starts with: `opentyped:packages/manifests@0.4.0`.
pub(crate) const PACKAGE: &str = "opentyped:packages/";

/// The version of the contract, which each name a module imports of it ends with, after an `@`.
pub(crate) const VERSION: &str = "0.4.0";

/// The names of what a module built for `packager` exports: what else a pack exports is how it
/// reads alias files.
pub(crate) const PACKAGER: [&str; 3] = ["manifest", "workspace", "fits"];

pub(crate) mod packager {
    #![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

    // stopslop:allow once -- both ends of one contract name it, and neither may use the other
    wasmtime::component::bindgen!({
        path: "../../package.wit",
        world: "packager",
        additional_derives: [PartialEq, Eq],
    });
}

pub(crate) mod aliaser {
    #![allow(missing_docs, clippy::all, clippy::pedantic, reason = "generated")]

    wasmtime::component::bindgen!({
        path: "../../package.wit",
        world: "aliaser",
        additional_derives: [PartialEq, Eq],
    });
}

/// A manifest's record: what it says of its package, made whole here. A file writes paths from its
/// own directory, and the crate has them from the root.
impl Manifest {
    /// Makes every path it writes, in `directory`, from the root, but those of its entries and its
    /// parent, which are followed where they are asked, and those of the workspace it is, which is
    /// a Workspace of its own.
    pub(crate) fn root(&mut self, directory: &str) {
        let layout = &mut self.layout;
        for one in layout.roots.iter_mut().chain(&mut layout.programs) {
            *one = RelativePath::new(directory).join_normalized(&*one).into_string();
        }
        self.stated().for_each(|one| one.root(directory));
    }

    /// Every package it states it takes: what it needs, and what it takes instead.
    pub(crate) fn stated(&mut self) -> impl Iterator<Item = &mut Dependency> {
        let replaced = self.replacements.iter_mut().map(|one| &mut one.by);
        self.dependencies.iter_mut().chain(replaced)
    }
}

/// A package a manifest names as needed.
impl Dependency {
    /// Makes the directory it is taken from, written in `directory`, from the root.
    pub(crate) fn root(&mut self, directory: &str) {
        if let Source::Local(path) = &mut self.source {
            *path = RelativePath::new(directory).join_normalized(&*path).into_string();
        }
    }
}

/// The name code calls a dependency by.
impl Name {
    /// The name, where code calls the dependency by one.
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Own(name) | Self::Given(name) => Some(name),
            Self::Namespaced => None,
        }
    }
}

/// Whether a version is one that a requirement takes.
impl Fit {
    /// Whether both are so: no when either is not, else not known when either is not known.
    pub(crate) const fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::No, _) | (_, Self::No) => Self::No,
            (Self::Yes, Self::Yes) => Self::Yes,
            _ => Self::Unknown,
        }
    }
}

/// What a workspace has for its members to inherit.
impl Offers {
    /// Whether these are all it has: some may be said elsewhere.
    pub(crate) const fn is_whole(&self) -> bool {
        matches!(self, Self::Known(_))
    }

    /// Each of them, as said.
    pub fn iter(&self) -> slice::Iter<'_, Offer> {
        match self {
            Self::Known(all) | Self::Partial(all) => all.iter(),
        }
    }

    /// Each of them, to be made whole.
    pub(crate) fn iter_mut(&mut self) -> slice::IterMut<'_, Offer> {
        match self {
            Self::Known(all) | Self::Partial(all) => all.iter_mut(),
        }
    }
}

impl<'a> IntoIterator for &'a Offers {
    type Item = &'a Offer;
    type IntoIter = slice::Iter<'a, Offer>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Offers {
    type Item = &'a mut Offer;
    type IntoIter = slice::IterMut<'a, Offer>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
