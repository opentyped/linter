//! The names a package offers after its own: `pkg/utils`.

use std::cmp::Reverse;

use word::path::along;

use crate::{Entry, lead::Lead, mapping::Mapping, mappings::Mappings};

/// The names a package offers after its own, the package itself the empty one.
#[derive(Clone, Debug)]
pub(crate) struct Exports {
    /// Of two names that fix as much of a text, the longer comes first: it is meant.
    mappings: Mappings,
    /// Whether what it does not offer leads nowhere.
    closed: bool,
}

impl Exports {
    /// What `entries` of the package in `directory` offer.
    pub(crate) fn new(directory: &str, entries: &[Entry]) -> Self {
        let mut names: Vec<&str> = entries.iter().map(|one| &*one.name).collect();
        names.sort_by_key(|name| (Reverse(name.len()), *name));
        names.dedup();
        let mapping = |name| {
            let paths = entries.iter().filter(|one| one.name == name && !one.path.is_empty());
            Mapping::new(name, paths.map(|one| along(directory, &one.path)).collect())
        };
        let closed = entries.iter().any(|one| one.path.is_empty());
        Self { mappings: names.into_iter().map(mapping).collect(), closed }
    }

    /// Where `name` leads, when it is offered.
    pub(crate) fn lead(&self, name: &str) -> Option<Lead> {
        self.mappings.lead(name)
    }

    pub(crate) const fn is_closed(&self) -> bool {
        self.closed
    }
}
