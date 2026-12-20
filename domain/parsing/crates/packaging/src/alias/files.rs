//! The alias files of a project: the names it has for its own files, as `@/button` for
//! `src/button`, each said for all that is below it.

use std::collections::{HashMap, hash_map::Entry};

use anyhow::Result;
use itertools::Itertools as _;
use relative_path::RelativePath;

use super::File;
use crate::{Listing, Pack, wildcard::Wildcard};

/// The alias files of a project that one pack reads, for each kind of them in order.
pub struct Files(Vec<FileMap>);

/// The alias files of one kind, by the directory they are in.
struct FileMap(HashMap<String, File>);

impl Files {
    /// What those in `listing` say that `pack` reads. Where what they name in a package is, `locate`
    /// says.
    pub(crate) fn read(
        pack: &Pack,
        listing: Listing,
        locate: impl Fn(&str) -> Option<String>,
    ) -> Result<Self> {
        let kinds = pack.alias_kinds().iter();
        let kinds = kinds.map(|names| FileMap::read(pack, listing, &locate, names));
        kinds.collect::<Result<_>>().map(Self)
    }

    /// What `text`, named in the file at `path`, is: of what `find` has at the paths it may be at.
    /// Where several files say it, and not the same, it is not known.
    pub fn resolve<T: PartialEq>(
        &self,
        path: &str,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        self.0.iter().find_map(|kind| {
            let speakers = kind.nearest(path)?.speakers(path).into_iter();
            let mut found =
                speakers.filter_map(|one| one.paths(text).iter().find_map(|path| find(path)));
            found.all_equal_value().ok()
        })
    }
}

impl FileMap {
    /// The files in `listing` of the kind called `names`, of which one stands for the next: where a
    /// directory has several, the first. Where what they name in a package is, `locate` says.
    fn read(
        pack: &Pack,
        listing: Listing,
        locate: &impl Fn(&str) -> Option<String>,
        names: &[String],
    ) -> Result<Self> {
        let mut all = HashMap::new();
        let paths = names.iter().flat_map(|name| listing.find_by_name(Wildcard::from(&**name)));
        for path in paths {
            let Entry::Vacant(first) = all.entry(path::directory(path).to_owned()) else {
                continue;
            };
            first.insert(File::read(pack, listing, locate, path)?);
        }
        Ok(Self(all))
    }

    /// The one in the nearest directory above the file at `path` that has one, its own first.
    fn nearest(&self, path: &str) -> Option<&File> {
        let mut above = RelativePath::new(path).ancestors().skip(1);
        above.find_map(|directory| self.0.get(directory.as_str()))
    }
}
