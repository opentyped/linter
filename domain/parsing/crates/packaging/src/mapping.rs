//! A name for others: `@/*` for `src/*`, `./icons/*` for `./dist/icons/*.js`.

use word::path::along;

use crate::pattern::Pattern;

/// A name, and the paths from the root it leads to, of which the first that is there counts:
/// none when it leads nowhere, which is not the same as no name.
#[derive(Clone, Debug)]
pub(crate) struct Mapping {
    pub(crate) name: Pattern,
    paths: Vec<String>,
}

impl Mapping {
    /// `name` for `paths`, where a `*` is what that of the name is.
    pub(crate) fn new(name: &str, paths: Vec<String>) -> Self {
        Self { name: Pattern::from(name), paths }
    }

    /// Its paths, with `capture` for each `*`.
    pub(crate) fn paths(&self, capture: &str) -> Vec<String> {
        self.paths.iter().map(|path| along("", &path.replace('*', capture))).collect()
    }
}
