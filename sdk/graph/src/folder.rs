//! A directory on the disk, and which of its files are the project's.

use std::{fs, path::Path};

use anyhow::{Context as _, Result};
use packager::Other;

use crate::{
    Package,
    module::{along, parent},
    pattern::starts,
};

/// What is read.
#[derive(Clone, Copy)]
pub(crate) struct Folder<'a> {
    pub(crate) root: &'a Path,
    /// Every file, from the root, sorted.
    pub(crate) paths: &'a [String],
}

impl<'a> Folder<'a> {
    pub(crate) fn has(&self, path: &str) -> bool {
        self.paths.binary_search_by(|one| one.as_str().cmp(path)).is_ok()
    }

    /// The files `is` says of by their names, wherever they are.
    pub(crate) fn called(&self, is: impl Fn(&str) -> bool) -> impl Iterator<Item = &'a String> {
        self.paths.iter().filter(move |path| path.rsplit('/').next().is_some_and(&is))
    }

    /// The file of it that the one at `path` means by `other`. One of a package from outside is not
    /// here.
    pub(crate) fn meant(&self, packages: &[Package], path: &str, other: &Other) -> Option<String> {
        let here = |path: &String| self.has(path);
        match other {
            Other::Beside(paths) => paths.iter().map(|one| along(parent(path), one)).find(here),
            Other::Packaged(names) => names.iter().find_map(|name| {
                let of = packages.iter().filter(|one| starts(name, one.called(), "/"));
                let of = of.max_by_key(|one| one.called().len())?;
                let rest = &name[of.called().len()..];
                Some(along(of.directory(), rest)).filter(here)
            }),
        }
    }

    /// What is in the file at `path`.
    pub(crate) fn text(&self, path: &str) -> Result<String> {
        let bytes = fs::read(self.root.join(path)).with_context(|| path.to_owned())?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }
}
