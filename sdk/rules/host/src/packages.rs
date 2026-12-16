//! What a rule may ask of manifests, answered.

use std::sync::Arc;

use graph::Workspace;
use packager::{Dependency, Offer, Purpose, manifests};

use crate::{
    bindings::opentyped::linter::packages::{Host, Package},
    project::Project,
};

/// The packages of a project.
pub(crate) struct Packages(pub(crate) Arc<Project>);

impl manifests::Host for Packages {}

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
        needs.filter(|one| one.purpose != Some(Purpose::Indirect)).cloned().collect()
    }

    fn replacements(&mut self, path: String) -> Vec<Dependency> {
        let graph = &self.0.graph;
        let packages = graph.packages.iter().filter(|package| package.path == path);
        let workspaces = graph.workspaces.iter().filter(|workspace| workspace.path == path);
        let own = packages.flat_map(|package| &package.manifest.instead);
        let all = own.chain(workspaces.flat_map(|workspace| &workspace.says.instead));
        all.map(|one| one.by.clone()).collect()
    }

    fn offered(&mut self, manifest: String) -> Vec<(String, Offer)> {
        let graph = &self.0.graph;
        let package = graph.packages.iter().find(|package| package.path == manifest);
        let around = package.into_iter().flat_map(|package| &package.inherits);
        let around = around.map(|at| &graph.workspaces[*at]);
        let each = |one: &Workspace| {
            let path = one.path.clone();
            one.says.offers.clone().into_iter().map(move |offer| (path.clone(), offer))
        };
        around.flat_map(each).collect()
    }
}
