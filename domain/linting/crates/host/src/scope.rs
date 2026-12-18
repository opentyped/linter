//! What one check covers: the request its rule is asked with.

use anyhow::Result;
use spec::{Check, inside, place};

use crate::{bindings::Request, located::located, repository::Repository};

impl Request {
    /// What `check` of the spec of `repository` covers: the files of its layer, or all.
    pub(crate) fn new(check: &Check, repository: &Repository) -> Result<Self> {
        let layers = &repository.spec.layers;
        let outer = check.layers.split_last().map_or(&[][..], |(_, outer)| outer);
        let mut request = Self {
            config: serde_json::to_string(&check.config)?,
            layers: check.layers.clone(),
            beside: inside(layers, outer),
            within: inside(layers, &check.layers),
            instances: Vec::new(),
            files: Vec::new(),
            sources: Vec::new(),
            untracked: Vec::new(),
        };
        for file in &repository.graph.files {
            let places = place(layers, located(file));
            let within = places.iter().map(|place| &place.layer).take(check.layers.len());
            if !within.eq(&check.layers) {
                continue;
            }
            let instance = check.layers.len().checked_sub(1).map(|at| places[at].instance.clone());
            let instance = instance.unwrap_or_default();
            if !request.instances.contains(&instance) {
                request.instances.push(instance);
            }
            request.files.push(file.path.clone());
            if repository.untracked.binary_search(&file.path).is_ok() {
                request.untracked.push(file.path.clone());
            }
            if file.language.is_some() && !file.test {
                request.sources.push(file.path.clone());
            }
        }
        Ok(request)
    }
}
