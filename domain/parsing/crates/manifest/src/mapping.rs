//! A name for others: `@/*` for `src/*`, `./icons/*` for `./dist/icons/*.js`.

use crate::{lead::Lead, pattern::Pattern};

/// A name, and where it leads.
#[derive(Clone, Debug)]
pub(crate) struct Mapping {
    pub(crate) name: Pattern,
    pub(crate) lead: Lead,
}

impl Mapping {
    /// `name` for `paths`, where a `*` is what that of the name is: nowhere when there are none.
    pub(crate) fn new(name: &str, paths: Vec<String>) -> Self {
        Self { name: Pattern::from(name), lead: Lead::from(paths) }
    }
}
