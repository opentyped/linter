pub use crate::guest::bindings::opentyped::packages::manifests::Fit;

impl From<bool> for Fit {
    fn from(fits: bool) -> Self {
        if fits { Self::Yes } else { Self::No }
    }
}
