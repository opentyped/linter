//! The names a package offers after its own: `pkg/utils`.

use std::cmp::Reverse;

use relative_path::RelativePath;

use crate::{
    Entry,
    aliases::{Alias, Aliases},
};

/// The names a package offers after its own, the package itself the empty one.
#[derive(Clone, Debug)]
pub(crate) struct Exports {
    /// Of two names that fix as much of a text, the longer comes first: it is meant.
    aliases: Aliases,
    /// Whether what it does not offer leads nowhere.
    closed: bool,
}

impl Exports {
    /// What `entries` of the package in `directory` offer.
    pub(crate) fn new(directory: &str, entries: &[Entry]) -> Self {
        let mut names: Vec<&str> = entries.iter().map(|one| &*one.name).collect();
        names.sort_by_key(|name| (Reverse(name.len()), *name));
        names.dedup();
        let alias = |name| {
            let paths = entries.iter().filter(|one| one.name == name && !one.path.is_empty());
            let from =
                |one: &Entry| RelativePath::new(directory).join_normalized(&one.path).into_string();
            Alias::new(name, paths.map(from).collect())
        };
        let closed = entries.iter().any(|one| one.path.is_empty());
        Self { aliases: names.into_iter().map(alias).collect(), closed }
    }

    /// Where `name` leads, when it is exported.
    pub(crate) fn paths(&self, name: &str) -> Option<Vec<String>> {
        self.aliases.paths(name)
    }

    pub(crate) const fn is_closed(&self) -> bool {
        self.closed
    }
}
