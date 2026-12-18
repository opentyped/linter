//! A package a manifest names as needed.

use word::path::along;

use crate::{Dependency, Source};

impl Dependency {
    /// Makes the directory it is taken from, written in `directory`, from the root.
    pub(crate) fn root(&mut self, directory: &str) {
        if let Source::Local(path) = &mut self.source {
            *path = along(directory, path);
        }
    }
}
