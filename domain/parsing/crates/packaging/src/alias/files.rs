//! The alias files of a project: the names it has for its own files, as `@/button` for
//! `src/button`, each said for all that is below it.

use anyhow::Result;
use itertools::Itertools as _;

use super::Kind;
use crate::{Pack, Tree};

/// The alias files of a project that one pack reads, for each kind of them in order.
pub struct Files(Vec<Kind>);

impl Files {
    /// What those in `tree` say that `pack` reads. Where what they name in a package is, `locate`
    /// says.
    pub(crate) fn read(
        pack: &Pack,
        tree: Tree,
        locate: impl Fn(&str) -> Option<String>,
    ) -> Result<Self> {
        let kinds = pack.alias_kinds().iter();
        kinds.map(|names| Kind::read(pack, tree, &locate, names)).collect::<Result<_>>().map(Self)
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
