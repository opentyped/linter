//! Recovery instructions for commands that require a specification.
use crate::database::next_setup;
use error::Error;

/// Add the next setup command only to an absent-spec diagnostic.
#[must_use]
pub fn guide_setup(directory: &std::path::Path, error: anyhow::Error) -> anyhow::Error {
    let reason = error.downcast_ref::<Error>().and_then(|e| e.reason.as_deref());
    if reason != Some(arch::MISSING_SPEC) {
        return error;
    }
    match next_setup(directory) {
        Ok(next) => next.explain(error.into()).into(),
        Err(storage) => storage,
    }
}
