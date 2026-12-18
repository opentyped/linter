use std::sync::Arc;

use graph::Graph;

use crate::bindings::opentyped::linter::packages::{Dependency, Host, Offer, Package};
use crate::repository::Repository;

/// What a rule may ask of the repository's packages and their manifests, with the needs that
/// are only indirect left out.
pub(crate) struct Packages(Arc<Repository>);

impl Packages {
    /// Those of `repository`.
    pub(crate) fn new(repository: Arc<Repository>) -> Self {
        Self(repository)
    }
}

impl Host for Packages {
    fn packaged(&mut self, path: String) -> Option<Package> {
        let graph = &self.0.graph;
        let package = graph.package(graph.file(&path)?)?;
        Some(Package { manifest: package.path.clone(), called_so: package.calls_so() })
    }

    fn dependencies(&mut self, manifest: String) -> Vec<Dependency> {
        let package = package(&self.0.graph, &manifest);
        let needs = package.into_iter().flat_map(|package| &package.manifest.dependencies);
        // What it does not need itself is there to be named, and for nothing to be said of.
        let needs = needs.filter(|one| one.purpose != Some(packaging::Purpose::Indirect));
        needs.map(Dependency::from).collect()
    }

    fn replacements(&mut self, path: String) -> Vec<Dependency> {
        let graph = &self.0.graph;
        let packages = graph.packages.iter().filter(|package| package.path == path);
        let workspaces = graph.workspaces.iter().filter(|workspace| workspace.path == path);
        let own = packages.flat_map(|package| &package.manifest.replacements);
        let all = own.chain(workspaces.flat_map(|workspace| &workspace.says.replacements));
        all.map(|one| Dependency::from(&one.by)).collect()
    }

    fn offered(&mut self, manifest: String) -> Vec<(String, Offer)> {
        let graph = &self.0.graph;
        let package = package(graph, &manifest);
        let inherited = package.into_iter().flat_map(|package| &package.inherits);
        let workspaces = inherited.map(|at| &graph.workspaces[*at]);
        let offers = |workspace: &graph::Workspace| {
            let offer = |offer: &packaging::Offer| {
                let what = Dependency::from(&offer.dependency);
                (workspace.path.clone(), Offer { name: offer.name.clone(), what })
            };
            workspace.says.offers.iter().map(offer).collect::<Vec<_>>()
        };
        workspaces.flat_map(offers).collect()
    }
}

/// The package of `graph` with the manifest at `path`.
fn package<'a>(graph: &'a Graph, path: &str) -> Option<&'a graph::Package> {
    graph.packages.iter().find(|package| package.path == path)
}
