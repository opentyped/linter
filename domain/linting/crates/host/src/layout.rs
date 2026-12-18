//! What a rule may ask of files, answered.

use std::sync::Arc;

use spec::{Located, place};

use crate::{
    bindings::opentyped::linter::files::{self, Host, Level},
    located::located,
    repository::Repository,
};

/// The files of a repository, and the layers they are in.
pub(crate) struct Layout(pub(crate) Arc<Repository>);

impl Host for Layout {
    fn is_known(&mut self, path: String) -> bool {
        self.0.graph.file(&path).is_some_and(|file| file.language.is_some())
    }

    fn exists(&mut self, path: String) -> bool {
        let graph = &self.0.graph;
        graph.file(&path).is_some() || graph.ignored.contains(&path)
    }

    fn unit(&mut self, path: String) -> String {
        let language = self.0.graph.file(&path).and_then(|file| file.language.as_ref());
        if !language.is_some_and(|language| language.shares()) {
            return path;
        }
        path.rsplit_once('/').map_or(".", |(directory, _)| directory).to_owned()
    }

    fn places(&mut self, path: String) -> Vec<files::Place> {
        let file = self.0.graph.file(&path);
        let file = file.map_or(Located { path: &path, joined: false }, located);
        let places = place(&self.0.spec.layers, file).into_iter();
        places
            .map(|place| files::Place {
                layer: place.layer,
                instance: place.instance,
                level: place.level.map(Level::from),
            })
            .collect()
    }
}

impl From<spec::Level> for Level {
    fn from(level: spec::Level) -> Self {
        match level {
            spec::Level::Std => Self::Std,
            spec::Level::External => Self::External,
            spec::Level::Domain => Self::Domain,
            spec::Level::Entrypoint => Self::Entrypoint,
        }
    }
}
