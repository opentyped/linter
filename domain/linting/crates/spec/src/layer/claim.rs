use crate::path::Path;

/// What a layer would claim of a file, were one of its globs to match: what is tried against them, the instance
/// it would be, and the file's path below that, when it is not the instance itself.
#[derive(Clone, Debug)]
pub(crate) struct Claim {
    /// What a glob of the layer has to match.
    pub(crate) tried: Path,
    /// The instance, as a path from where the globs are.
    pub(crate) path: Path,
    /// The file's path from the instance.
    pub(crate) below: Option<Path>,
}
