use std::sync::Arc;

use spec::Path;

use crate::{
    bindings::opentyped::linter::files::{Host, Place},
    layout::Layout,
    repository::Repository,
};

/// What a rule may ask of the repository's files: whether each is there and in a language,
/// what module it is part of, and where it is in the layers.
pub(crate) struct Files {
    repository: Arc<Repository>,
    layout: Arc<Layout>,
}

impl Files {
    /// Those of `repository`, laid out in `layout`.
    pub(crate) fn new(repository: Arc<Repository>, layout: Arc<Layout>) -> Self {
        Self { repository, layout }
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
        let file = self.repository.graph.file(&path);
        if !file
            .and_then(|file| file.language.as_ref())
            .is_some_and(|language| language.definition.shares())
        {
            return path;
        }
        // The root is `.` to rules.
        match word::path::parent(&path) {
            "" => ".".to_owned(),
            directory => directory.to_owned(),
        }
    }

    fn places(&mut self, path: String) -> Vec<Place> {
        let (all, layers) = (&self.repository.graph.files, self.repository.spec.layers());
        // They are sorted by path. A path that is no file is placed as it is written.
        let places = match all.binary_search_by(|file| file.path.as_str().cmp(&path)) {
            Ok(at) => self.layout.of(at as u32).to_vec(),
            Err(_) => layers.place(&spec::File::Plain(Path::from(&*path))),
        };
        places.into_iter().map(Place::from).collect()
    }
}
