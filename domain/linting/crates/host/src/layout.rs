use std::slice::Iter;

use graph::{File, Graph};
use spec::{
    Path, Spec,
    layer::{self, Files, Instance},
};

/// Where each of the repository's files is in the spec's layers.
pub struct Layout {
    /// Each file as layers see it, in the order of the graph.
    files: Files,
    /// The layers each is in, outermost first, by its number in the graph.
    places: Vec<Vec<Instance>>,
}

impl Layout {
    /// That of the files of `graph` in the layers of `spec`.
    #[must_use]
    pub fn new(spec: &Spec, graph: &Graph) -> Self {
        let (files, layers): (Files, _) = (graph.files.iter().map(locate).collect(), spec.layers());
        let places = files.iter().map(|file| layers.place(file)).collect();
        Self { files, places }
    }

    /// The layers the file at `at` among the graph's files is in, outermost first.
    #[must_use]
    pub fn of(&self, at: u32) -> &[Instance] {
        &self.places[at as usize]
    }

    /// Where `path` is in the layers of `spec`: as a file of `graph`, it is laid out; a path
    /// that is no file of it is placed as written.
    pub(crate) fn place(&self, spec: &Spec, graph: &Graph, path: &str) -> Vec<Instance> {
        // The graph's files are sorted by path.
        match graph.files.binary_search_by(|file| file.path.as_str().cmp(path)) {
            Ok(at) => self.places[at].clone(),
            Err(_) => spec.layers().place(&layer::File::Plain(Path::from(path))),
        }
    }

    /// The layers of each of the graph's files, in its order.
    pub fn iter(&self) -> Iter<'_, Vec<Instance>> {
        self.places.iter()
    }

    /// The graph's files, as layers see them.
    #[must_use]
    pub fn files(&self) -> &Files {
        &self.files
    }
}

impl<'a> IntoIterator for &'a Layout {
    type Item = &'a Vec<Instance>;
    type IntoIter = Iter<'a, Vec<Instance>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// `file`, as layers see it: one with the directory of its stem where each file of its language is
/// a module of its own, as `wallet.rs` is `wallet`.
fn locate(file: &File) -> layer::File {
    let path = Path::from(&*file.path);
    let joined = file
        .language
        .as_ref()
        .is_some_and(|language| language.definition.imports.has_file_modules());
    if joined { layer::File::Stem(path) } else { layer::File::Plain(path) }
}
