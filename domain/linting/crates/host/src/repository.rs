use std::{collections::BTreeSet, path::PathBuf};

use graph::{File, Graph, Reference, Revision};
use spec::{
    Path, Spec,
    layer::{self, Places},
};

/// The repository that is checked: as it was read, and the spec it is held to.
pub struct Repository {
    /// Its root: the directory every path is relative to.
    pub root: PathBuf,
    /// Its stopslop.spec.
    pub spec: Spec,
    /// Digest of the exact text parsed as the spec.
    pub spec_revision: Revision,
    /// Its files and their code, as they were read.
    pub graph: Graph,
    /// The files Git does not track yet.
    pub untracked: BTreeSet<String>,
}

impl Repository {
    /// Reference positions in a rule's evidence count only sites exposed to that rule.
    pub(crate) fn references(&self, file: &File) -> impl Iterator<Item = &Reference> {
        self.graph.references_of(file).iter().filter(|site| !site.test)
    }

    /// Only bytes used for this check can identify a line in a later preview.
    pub(crate) fn revision(&self, path: &str) -> Option<Revision> {
        if path == Spec::FILE {
            return Some(self.spec_revision);
        }
        self.graph.file(path)?.revision
    }

    /// Where each of its files is in the layers of its spec.
    #[must_use]
    pub fn places(&self) -> Places {
        let layers = self.spec.layers();
        let placed = |file: &File| {
            let file = locate(file);
            let instances = layers.place(&file);
            (file, instances)
        };
        self.graph.files.iter().map(placed).collect()
    }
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
