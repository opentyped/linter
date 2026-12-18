use anyhow::Result;
use graph::File;
use spec::{Name, layer::Chain, rule::Check};

use super::Request;
use crate::{places::Places, repository::Repository};

/// What one check covers: the request its rule is asked with.
impl Request {
    /// What `check` covers in `repository`, its files placed by `places`: the files of its
    /// layer, or all.
    pub(crate) fn new(check: &Check, repository: &Repository, places: &Places) -> Result<Self> {
        let chain = check.chain();
        let (layers, depth) = (repository.spec.layers(), chain.names().len());
        let outer = chain.around();
        let named = |chains: Vec<Chain>| chains.iter().map(ToString::to_string).collect();
        let mut request = Self {
            config: serde_json::to_string(check.setting())?,
            layers: chain.names().iter().map(Name::to_string).collect(),
            beside: named(layers.inside(&outer)),
            within: named(layers.inside(chain)),
            instances: Vec::new(),
            files: Vec::new(),
            sources: Vec::new(),
            untracked: Vec::new(),
        };
        for (file, instances) in repository.graph.files.iter().zip(places) {
            if instances.iter().map(|place| &place.layer).take(depth).eq(chain.names()) {
                // At the top, the instance is the root.
                let instance =
                    depth.checked_sub(1).map_or("", |innermost| instances[innermost].path.as_str());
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
