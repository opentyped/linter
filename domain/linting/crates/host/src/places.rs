use std::slice::Iter;

use graph::{File, Graph};
use spec::{
    Path, Spec,
    layer::{self, Files, Instance},
};

/// Where each of the repository's files is in the spec's layers.
pub struct Places {
    /// Each file as layers see it, in the order of the graph.
    files: Files,
    /// The layers each is in, outermost first, by its number in the graph.
    instances: Vec<Vec<Instance>>,
}

impl Places {
    /// Those of the files of `graph` in the layers of `spec`.
    #[must_use]
    pub fn new(spec: &Spec, graph: &Graph) -> Self {
        let (files, layers): (Files, _) = (graph.files.iter().map(locate).collect(), spec.layers());
        let instances = files.iter().map(|file| layers.place(file)).collect();
        Self { files, instances }
    }

    /// The layers the file at `at` among the graph's files is in, outermost first.
    #[must_use]
    pub fn of(&self, at: u32) -> &[Instance] {
        &self.instances[at as usize]
    }

    /// Where `path` is in the layers of `spec`: as a file of `graph`, its place here; a path
    /// that is no file of it is placed as written.
    pub(crate) fn place(&self, spec: &Spec, graph: &Graph, path: &str) -> Vec<Instance> {
        match at(graph, path) {
            Some(at) => self.instances[at].clone(),
            None => spec.layers().place(&layer::File::Plain(Path::from(path))),
        }
    }

    /// The file of `graph` at `path`, as layers see it; nothing for a path that is no file of it.
    pub(crate) fn file(&self, graph: &Graph, path: &str) -> Option<&layer::File> {
        at(graph, path).and_then(|at| self.files.iter().nth(at))
    }

    /// The layers of each of the graph's files, in its order.
    pub fn iter(&self) -> Iter<'_, Vec<Instance>> {
        self.instances.iter()
    }

    /// The graph's files, as layers see them.
    #[must_use]
    pub fn files(&self) -> &Files {
        &self.files
    }
}

impl<'a> IntoIterator for &'a Places {
    type Item = &'a Vec<Instance>;
    type IntoIter = Iter<'a, Vec<Instance>>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Where the file at `path` is among those of `graph`, which are sorted by path.
fn at(graph: &Graph, path: &str) -> Option<usize> {
    graph.files.binary_search_by(|file| file.path.as_str().cmp(path)).ok()
}

/// `file`, as layers see it: one with the directory of its stem where each file of its language is
/// a module of its own, as `wallet.rs` is `wallet`.
fn locate(file: &File) -> layer::File {
    let path = Path::from(&*file.path);
    let joined = file
        .language
        .as_ref()
        .is_some_and(|language| language.definition.modules.has_file_modules());
    if joined { layer::File::Stem(path) } else { layer::File::Plain(path) }
}
