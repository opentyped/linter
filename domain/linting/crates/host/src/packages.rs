//! What a rule may ask of manifests, answered.

use std::sync::Arc;

use graph::Workspace;

use crate::{
    bindings::opentyped::linter::packages::{
        Dependency, Host, Offer, Package, Purpose, Source, Version,
    },
    project::Project,
};

/// The packages of a project.
pub(crate) struct Packages(pub(crate) Arc<Project>);

/// The same, as a rule is told it: what it may know is for this domain to say.
impl From<&packager::Dependency> for Dependency {
    fn from(one: &packager::Dependency) -> Self {
        let purpose = |purpose| match purpose {
            packager::Purpose::Use => Purpose::Use,
            packager::Purpose::Build => Purpose::Build,
            packager::Purpose::Peer => Purpose::Peer,
            packager::Purpose::Development => Purpose::Development,
            packager::Purpose::Indirect => Purpose::Indirect,
        };
        Self {
            called: one.called.clone(),
            renamed: one.renamed,
            package: one.package.clone(),
            version: match &one.version {
                packager::Version::Unsaid => Version::Unsaid,
                packager::Version::Unknown => Version::Unknown,
                packager::Version::Is(version) => Version::Is(version.clone()),
            },
            purpose: one.purpose.map(purpose),
            source: match &one.source {
                packager::Source::Registry => Source::Registry,
                packager::Source::Project => Source::Project,
                packager::Source::Together => Source::Together,
                packager::Source::Directory(path) => Source::Directory(path.clone()),
                packager::Source::Address(address) => Source::Address(address.clone()),
                packager::Source::Inherited(name) => Source::Inherited(name.clone()),
                packager::Source::Unknown => Source::Unknown,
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
        let needs = needs.filter(|one| one.purpose != Some(packager::Purpose::Indirect));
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
            let offer = |offer: &packager::Offer| {
                let what = Dependency::from(&offer.what);
                (one.path.clone(), Offer { name: offer.name.clone(), what })
            };
            one.says.offers.iter().map(offer).collect::<Vec<_>>()
        };
        around.flat_map(each).collect()
    }
}
