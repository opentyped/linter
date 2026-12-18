use graph::{File, Graph};
use spec::{Instance, Path, Spec};

/// Where each of the repository's files is in the spec's layers.
pub(crate) struct Layout(Vec<Vec<Instance>>);

impl Layout {
    /// That of the files of `graph` in the layers of `spec`.
    pub(crate) fn new(spec: &Spec, graph: &Graph) -> Self {
        let layers = spec.layers();
        Self(graph.files.iter().map(|file| layers.place(&locate(file))).collect())
    }

    /// The layers the file at `at` among the repository's files is in, outermost first.
    pub(crate) fn of(&self, at: u32) -> &[Instance] {
        &self.0[at as usize]
    }
}

/// `file`, as layers see it.
#[must_use]
pub fn locate(file: &File) -> spec::File {
    let path = Path::from(&*file.path);
    let joined = file.language.as_ref().is_some_and(|language| language.definition.joins());
    if joined { spec::File::Stem(path) } else { spec::File::Plain(path) }
}
