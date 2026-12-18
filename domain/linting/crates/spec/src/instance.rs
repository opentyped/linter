use crate::path::Path;

/// Where a layer would hold a file: what is tried against its globs, the instance it would be, and the file's
/// path below that, when it is not the instance itself.
#[derive(Clone, Debug)]
pub(crate) struct Instance {
    /// What a glob of the layer has to match.
    pub(crate) tried: Path,
    /// The instance, as a path from where the globs are.
    pub(crate) path: Path,
    /// The file's path from the instance.
    pub(crate) below: Option<Path>,
}
