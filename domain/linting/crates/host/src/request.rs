//! What one check covers: the request its rule is asked with.

use anyhow::Result;
use graph::File;
use spec::{Chain, Check, Name};

use crate::{bindings::Request, codebase::Codebase, repository::Repository};

impl Request {
    /// What `check` covers in `codebase`: the files of its layer, or all.
    pub(crate) fn new(check: &Check, codebase: &Codebase) -> Result<Self> {
        let (repository, depth) = (&codebase.repository, check.layers.len());
        let layers = repository.spec.layers();
        let chain: Chain = check.layers.iter().map(|name| Name::from(&**name)).collect();
        let outer: Chain = chain.names().iter().take(depth.saturating_sub(1)).cloned().collect();
        let named = |chains: Vec<Chain>| chains.iter().map(ToString::to_string).collect();
        let mut request = Self {
            config: serde_json::to_string(&check.config)?,
            layers: check.layers.clone(),
            beside: named(layers.inside(&outer)),
            within: named(layers.inside(&chain)),
            instances: Vec::new(),
            files: Vec::new(),
            sources: Vec::new(),
            untracked: Vec::new(),
        };
        for (at, file) in (0..).zip(&repository.graph.files) {
            let places = codebase.layout.of(at);
            if places.iter().map(|place| &place.layer).take(depth).eq(chain.names()) {
                // At the top, the instance is the root.
                let instance = depth
                    .checked_sub(1)
                    .map_or("", |innermost| places[innermost].instance.as_str());
                request.add(file, instance, repository);
            }
        }
        Ok(request)
    }

    /// Adds `file` of `repository`, in `instance` of the check's layer.
    fn add(&mut self, file: &File, instance: &str, repository: &Repository) {
        if !self.instances.iter().any(|one| one == instance) {
            self.instances.push(instance.to_owned());
        }
        self.files.push(file.path.clone());
        if repository.untracked.contains(&file.path) {
            self.untracked.push(file.path.clone());
        }
        if file.language.is_some() && !file.test {
            self.sources.push(file.path.clone());
        }
    }
}
