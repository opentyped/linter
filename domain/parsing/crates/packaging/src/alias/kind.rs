//! A kind of alias file, named by a list of names of which one stands for the next: the files of
//! it, by the directory they are in.

use std::collections::{HashMap, hash_map::Entry};

use anyhow::Result;
use relative_path::RelativePath;

use super::File;
use crate::{Pack, Tree, wildcard::Wildcard};

/// The alias files of one kind, by the directory they are in: where a directory has several, the
/// first name of the kind.
pub(crate) struct Kind(HashMap<String, File>);

impl Kind {
    /// The files in `tree` called one of `names`, of which one stands for the next, as `pack`
    /// reads them. Where what they name in a package is, `locate` says.
    pub(crate) fn read(
        pack: &Pack,
        tree: Tree,
        locate: &impl Fn(&str) -> Option<String>,
        names: &[String],
    ) -> Result<Self> {
        let mut all = HashMap::new();
        let paths = names.iter().flat_map(|name| tree.find_by_name(Wildcard::from(&**name)));
        for path in paths {
            let Entry::Vacant(first) = all.entry(path::directory(path).to_owned()) else {
                continue;
            };
            first.insert(File::read(pack, tree, locate, path)?);
        }
        Ok(Self(all))
    }

    /// The one in the nearest directory above the file at `path` that has one, its own first.
    pub(crate) fn nearest(&self, path: &str) -> Option<&File> {
        RelativePath::new(path)
            .ancestors()
            .skip(1)
            .find_map(|directory| self.0.get(directory.as_str()))
    }
}
