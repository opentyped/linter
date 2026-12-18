use std::{collections::BTreeSet, path::PathBuf, sync::Arc};

use graph::Graph;
use spec::Spec;

/// The repository that is checked: as it was read, and the spec it is held to.
pub struct Repository {
    /// Its root: the directory every path is relative to.
    pub root: PathBuf,
    /// Its arch.spec.
    pub spec: Spec,
    /// Its files and their code, as they were read.
    pub graph: Arc<Graph>,
    /// The files Git does not track yet.
    pub untracked: BTreeSet<String>,
}
