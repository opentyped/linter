//! The alias files of one kind, by the directory they are in.

use std::collections::{HashMap, hash_map::Entry};

use anyhow::Result;
use word::path::{above, parent};

use super::File;
use crate::{Pack, Packages, Tree, wildcard::Wildcard};

/// The alias files of one kind, by the directory they are in: where a directory has several, the
/// first name of the kind.
pub(crate) struct FileMap(HashMap<String, File>);

impl FileMap {
    /// What those in `tree` say whose names are of `kind`, of which one stands for the next,
    /// `pack` reading them. What they name in a package is looked for among `packages`.
    pub(crate) fn read(
        pack: &Pack,
        tree: Tree,
        packages: &Packages,
        kind: &[String],
    ) -> Result<Self> {
        let mut all = HashMap::new();
        let paths = kind.iter().flat_map(|name| tree.find_by_name(Wildcard::from(&**name)));
        for path in paths {
            let Entry::Vacant(first) = all.entry(parent(path).to_owned()) else { continue };
            first.insert(File::read(pack, tree, packages, path)?);
        }
        Ok(Self(all))
    }

    /// The one in the nearest directory above the file at `path` that has one, its own first.
    pub(crate) fn nearest(&self, path: &str) -> Option<&File> {
        above(path).find_map(|directory| self.0.get(directory))
    }
}
