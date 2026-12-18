use crate::{Finding, Path};

/// What a filter took of some files.
#[derive(Clone, Debug, Default)]
pub struct Selection {
    /// The files it took, in their order.
    pub paths: Vec<Path>,
    /// What is wrong with the spec, for each glob that is no path or takes none of them.
    pub findings: Vec<Finding>,
}
