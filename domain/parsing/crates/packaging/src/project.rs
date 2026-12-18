//! The files of a project, on the disk.

use std::{fs, path::Path};

use anyhow::{Context as _, Result};

use crate::pattern::Pattern;

/// Where a project is, and its files.
#[derive(Clone, Copy, Debug)]
pub struct Project<'a> {
    /// The directory paths are from.
    pub root: &'a Path,
    /// Every file, from the root, sorted, but those that are not read.
    pub paths: &'a [String],
}

impl<'a> Project<'a> {
    pub(crate) fn has(&self, path: &str) -> bool {
        self.paths.binary_search_by(|one| one.as_str().cmp(path)).is_ok()
    }

    /// The files whose name `pattern` fits, wherever they are.
    pub(crate) fn find_named(
        &self,
        pattern: Pattern,
    ) -> impl Iterator<Item = &'a String> + use<'a> {
        let named = move |path: &&String| {
            path.rsplit('/').next().is_some_and(|name| pattern.fit(name).is_some())
        };
        self.paths.iter().filter(named)
    }

    /// What is in the file at `path`, where bytes that are no text are replaced.
    pub(crate) fn text(&self, path: &str) -> Result<String> {
        let bytes = fs::read(self.root.join(path)).with_context(|| path.to_owned())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
