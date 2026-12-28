//! The files of a project, as they are listed from its root.

use std::path::Path;

use anyhow::{Context as _, Result};
use relative_path::RelativePath;

use crate::wildcard::Wildcard;

/// The files of a project as they are listed, and the directory they are in.
#[derive(Clone, Copy, Debug)]
pub struct Listing<'a> {
    /// The directory paths are from.
    pub root: &'a Path,
    /// Every file, from the root, sorted, but those that are not read.
    pub paths: &'a [String],
}

impl<'a> Listing<'a> {
    pub(crate) fn has(&self, path: &str) -> bool {
        self.paths.binary_search_by(|one| one.as_str().cmp(path)).is_ok()
    }

    /// The files whose name `wildcard` fits, wherever they are.
    pub(crate) fn find_by_name(
        &self,
        wildcard: Wildcard,
    ) -> impl Iterator<Item = &'a String> + use<'a> {
        let named = move |path: &&String| {
            RelativePath::new(path).file_name().is_some_and(|name| wildcard.fit(name).is_some())
        };
        self.paths.iter().filter(named)
    }

    /// What is in the file at `path`, where bytes that are no text are replaced.
    pub(crate) fn text(&self, path: &str) -> Result<String> {
        let bytes = io::read_rooted(self.root, path, u64::MAX).with_context(|| path.to_owned())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
