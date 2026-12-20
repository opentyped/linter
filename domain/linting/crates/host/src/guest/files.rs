use std::sync::Arc;

use spec::{Path, layer, layer::Places};

use crate::{
    contract::files::{Host, Instance},
    repository::Repository,
};

/// What a rule may ask of the repository's files: whether each is there and in a language,
/// what module it is part of, and where it is in the layers.
pub(crate) struct Files {
    repository: Arc<Repository>,
    places: Arc<Places>,
}

impl Files {
    /// Those of `repository`, its files placed by `places`.
    pub(crate) fn new(repository: Arc<Repository>, places: Arc<Places>) -> Self {
        Self { repository, places }
    }
}

impl Host for Files {
    fn is_known(&mut self, path: String) -> bool {
        self.repository.graph.file(&path).is_some_and(|file| file.language.is_some())
    }

    fn exists(&mut self, path: String) -> bool {
        let graph = &self.repository.graph;
        graph.file(&path).is_some() || graph.ignored.contains(&path)
    }

    fn unit(&mut self, path: String) -> String {
        let language = self.repository.graph.file(&path).and_then(|file| file.language.as_ref());
        if !language.is_some_and(|language| language.definition.modules.has_directory_modules()) {
            return path;
        }
        // The root is `.` to rules.
        match path::directory(&path) {
            "" => ".".to_owned(),
            directory => directory.to_owned(),
        }
    }

    fn stem(&mut self, path: String) -> Option<String> {
        self.places.file(&path)?.stem().map(String::from)
    }

    fn instances(&mut self, path: String) -> Vec<Instance> {
        // A path that is no file is placed as written.
        let instances = self.places.get(&path).map_or_else(
            || self.repository.spec.layers().place(&layer::File::Plain(Path::from(&*path))),
            <[_]>::to_vec,
        );
        instances.into_iter().map(Instance::from).collect()
    }
}
