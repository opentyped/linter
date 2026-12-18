use std::sync::Arc;

use graph::File;
use spec::{Path, Place};

use crate::{
    bindings::opentyped::linter::files::{self, Host},
    repository::Repository,
};

/// The repository's files laid out in the spec's layers.
pub(crate) struct Layout {
    repository: Arc<Repository>,
    /// The layers each of its files is in, outermost first, in the order of its files.
    placements: Vec<Vec<Place>>,
}

impl Layout {
    /// That of `repository`.
    pub(crate) fn new(repository: Arc<Repository>) -> Self {
        let layers = repository.spec.layers();
        let placements = repository.graph.files.iter().map(|file| layers.place(&locate(file)));
        Self { placements: placements.collect(), repository }
    }

    /// The layers the file at `at` among the repository's files is in.
    pub(crate) fn of(&self, at: u32) -> &[Place] {
        &self.placements[at as usize]
    }
}

/// What a rule may ask of the files: the guests of all checks share it.
impl Host for Arc<Layout> {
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

    fn places(&mut self, path: String) -> Vec<files::Place> {
        let all = &self.repository.graph.files;
        // They are sorted by path. A path that is no file is placed as it is written.
        let places = match all.binary_search_by(|file| file.path.as_str().cmp(&path)) {
            Ok(at) => self.placements[at].clone(),
            Err(_) => self.repository.spec.layers().place(&spec::File::Plain(Path::from(&*path))),
        };
        places.into_iter().map(files::Place::from).collect()
    }
}

/// `file`, as layers see it.
#[must_use]
pub fn locate(file: &File) -> spec::File {
    let path = Path::from(&*file.path);
    let joined = file.language.as_ref().is_some_and(|language| language.definition.joins());
    if joined { spec::File::Stem(path) } else { spec::File::Plain(path) }
}
