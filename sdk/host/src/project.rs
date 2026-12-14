use std::{path::PathBuf, sync::Arc};

use graph::Graph;
use spec::Spec;

/// What is checked, as every rule sees it.
pub struct Project {
    /// The directory every path is relative to.
    pub root: PathBuf,
    /// What it is held to.
    pub spec: Spec,
    /// What it is.
    pub graph: Arc<Graph>,
    /// The files Git does not track yet, sorted.
    pub untracked: Vec<String>,
}
