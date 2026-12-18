use crate::Path;

/// Where a file is at home: the innermost instance of a layer it is in, and the manifest of its package, each
/// when there is one. What files of one home declare may belong together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    instance: Option<Path>,
    manifest: Option<Path>,
}

impl Home {
    /// The home in the instance at `instance`, of the package of `manifest`.
    pub(crate) const fn new(instance: Option<Path>, manifest: Option<Path>) -> Self {
        Self { instance, manifest }
    }
}
