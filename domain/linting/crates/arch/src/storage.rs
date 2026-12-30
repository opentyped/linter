//! Architecture pins are versioned alongside the spec.
use crate::{draft::Draft, errors::classify, files};
use anyhow::{Context as _, Result};
use error::Kind;
use spec::{Lock, Stored};
use std::path::Path;

pub(crate) fn store<T: Stored>(
    root: &Path,
    record: &T,
    verify: impl FnOnce() -> Result<()>,
) -> Result<()> {
    let content = record.to_string();
    let draft = Draft::write(root, T::FILE, &content)?;
    verify()?;
    draft.publish().map(drop).context(T::FILE)
}

fn stored<T: Stored>(text: &str) -> Result<T> {
    text.parse().map_err(|error| {
        if T::FILE == Lock::FILE {
            classify(
                error,
                Kind::FailedPrecondition,
                "invalid architecture lock: restore valid pins or review and run `stopslop lock --update`",
            )
        } else {
            error
        }
    })
}

pub(crate) fn load<T: Stored>(root: &Path) -> Result<Option<T>> {
    files::text(root, T::FILE)
        .and_then(|text| text.as_deref().map(stored).transpose())
        .context(T::FILE)
}
