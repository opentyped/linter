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
struct FileMap {
    files: HashMap<String, File>,
    sources: HashMap<String, Vec<String>>,
}

impl Files {
    /// What those in `listing` say that `pack` reads. Where what they name in a package is, `locate`
    /// says.
    pub(crate) fn read(
        listing: Listing,
        pack: &Pack,
        locate: impl Fn(&str) -> Option<String>,
    ) -> Result<Self> {
        let mut cache = HashMap::new();
        let mut read = |path: &str| File::read(listing, pack, &locate, &mut cache, path);
        let kinds = pack.alias_kinds().iter();
        let kinds = kinds.map(|names| FileMap::read(listing, pack, &mut read, names));
        kinds.collect::<Result<_>>().map(Self)
    }

    /// Resolve `text` from `path`. Only files without a match try the next kind.
    /// All matches, including fallbacks, must agree.
    pub fn resolve<T: PartialEq>(
        &self,
        path: &str,
        text: &str,
        find: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        let mut known = None;
        for kind in &self.0 {
            let Some(file) = kind.nearest(path) else { continue };
            let from_source = kind.sources.values().flatten().any(|ending| path.ends_with(ending));
            let sources = from_source.then_some(&kind.sources);
            let mut missing = false;
            let matches = file.speakers(path).into_iter().filter_map(|speaker| {
                let target = speaker.paths(text, sources).iter().find_map(|path| find(path));
                missing |= target.is_none();
                target
            });
            known = match known.into_iter().chain(matches).all_equal_value() {
                Ok(target) if !missing => return Some(target),
                Ok(target) => Some(target),
                Err(None) => None,
                Err(Some(_)) => return None,
            };
        }
        known
    }
}

impl FileMap {
    /// The files in `listing` of the kind called `names`, of which one stands for the next: where a
    /// directory has several, the first.
    fn read(
        listing: Listing,
        pack: &Pack,
        read: &mut impl FnMut(&str) -> Result<File>,
        names: &[String],
    ) -> Result<Self> {
        let mut all = HashMap::new();
        let paths = names.iter().flat_map(|name| listing.find_by_name(Wildcard::from(&**name)));
        for path in paths {
            let Entry::Vacant(first) = all.entry(path::directory(path).to_owned()) else {
                continue;
            };
            first.insert(read(path)?);
        }
        // Manifest subpaths name runtime files, even for a source importer.
        let matches = |pattern: Wildcard| names.iter().any(|name| pattern.fit(name).is_some());
        let sources = if pack.manifest_name().is_some_and(matches) {
            HashMap::new()
        } else {
            pack.language.definition.modules.extensions.sources.clone()
        };
        Ok(Self { files: all, sources })
    }

    /// The one in the nearest directory above the file at `path` that has one, its own first.
    fn nearest(&self, path: &str) -> Option<&File> {
        let mut above = RelativePath::new(path).ancestors().skip(1);
        above.find_map(|directory| self.files.get(directory.as_str()))
    }
}
