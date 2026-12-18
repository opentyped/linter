//! What a rule may ask of manifests, answered.

use std::sync::Arc;

use graph::Workspace;

use crate::{
    bindings::opentyped::linter::packages::{
        Dependency, Host, Offer, Package, Purpose, Source, Version,
    },
    repository::Repository,
};

/// The packages of a repository.
pub(crate) struct Packages(pub(crate) Arc<Repository>);

/// The same, as a rule is told it: what it may know is for this domain to say.
impl From<&manifest::Dependency> for Dependency {
    fn from(one: &manifest::Dependency) -> Self {
        let purpose = |purpose| match purpose {
            manifest::Purpose::Use => Purpose::Use,
            manifest::Purpose::Build => Purpose::Build,
            manifest::Purpose::Peer => Purpose::Peer,
            manifest::Purpose::Development => Purpose::Development,
            manifest::Purpose::Indirect => Purpose::Indirect,
        };
        Self {
            called: one.called.clone(),
            renamed: one.renamed,
            package: one.package.clone(),
            version: match &one.version {
                manifest::Version::Unsaid => Version::Unsaid,
                manifest::Version::Unknown => Version::Unknown,
                manifest::Version::Is(version) => Version::Is(version.clone()),
            },
            purpose: one.purpose.map(purpose),
            optional: one.optional,
            source: match &one.source {
                manifest::Source::Registry => Source::Registry,
                manifest::Source::Project => Source::Project,
                manifest::Source::Together => Source::Together,
                manifest::Source::Directory(path) => Source::Directory(path.clone()),
                manifest::Source::Address(address) => Source::Address(address.clone()),
                manifest::Source::Inherited(name) => Source::Inherited(name.clone()),
                manifest::Source::Unknown => Source::Unknown,
            },
            inherited: one.inherited.clone(),
            line: one.line,
        }
    }
}

impl Host for Packages {
    fn packaged(&mut self, path: String) -> Option<Package> {
        let graph = &self.0.graph;
        let package = graph.package(graph.file(&path)?)?;
        let called_so = package.calls_so();
        Some(Package { manifest: package.path.clone(), called_so })
    }

    fn dependencies(&mut self, manifest: String) -> Vec<Dependency> {
        let package = self.0.graph.packages.iter().find(|package| package.path == manifest);
        let needs = package.into_iter().flat_map(|package| &package.manifest.dependencies);
        // What it does not need itself is there to be named, and for nothing to be said of.
        let needs = needs.filter(|one| one.purpose != Some(manifest::Purpose::Indirect));
        needs.map(Dependency::from).collect()
    }

    fn replacements(&mut self, path: String) -> Vec<Dependency> {
        let graph = &self.0.graph;
        let packages = graph.packages.iter().filter(|package| package.path == path);
        let workspaces = graph.workspaces.iter().filter(|workspace| workspace.path == path);
        let own = packages.flat_map(|package| &package.manifest.instead);
        let all = own.chain(workspaces.flat_map(|workspace| &workspace.says.instead));
        all.map(|one| Dependency::from(&one.by)).collect()
    }

    fn offered(&mut self, manifest: String) -> Vec<(String, Offer)> {
        let graph = &self.0.graph;
        let package = graph.packages.iter().find(|package| package.path == manifest);
        let around = package.into_iter().flat_map(|package| &package.inherits);
        let around = around.map(|at| &graph.workspaces[*at]);
        let each = |one: &Workspace| {
            let offer = |offer: &manifest::Offer| {
                let what = Dependency::from(&offer.what);
                (one.path.clone(), Offer { name: offer.name.clone(), what })
            };
            one.says.offers.iter().map(offer).collect::<Vec<_>>()
        };
        around.flat_map(each).collect()
    }
}
