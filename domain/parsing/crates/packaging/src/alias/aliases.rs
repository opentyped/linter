//! Names for paths, looked through together: `@/*` for `src/*`, `./icons/*` for
//! `./dist/icons/*.js`.

use relative_path::RelativePath;

use crate::wildcard::Wildcard;

/// A name, and the paths from the root it leads to, of which the first that is there counts:
/// none when it leads nowhere, which is not the same as no name.
#[derive(Clone, Debug)]
pub(crate) struct Alias {
    name: Wildcard,
    paths: Vec<String>,
}

/// Aliases, in the order they are preferred where two fit as well.
#[derive(Clone, Debug, Default)]
pub(crate) struct Aliases(Vec<Alias>);

impl Aliases {
    /// The paths of the one that fixes most of `text`, of two that fix as much the first; none
    /// when none is for it.
    pub(crate) fn paths(&self, text: &str) -> Option<Vec<String>> {
        let fitting = self.0.iter().filter_map(|one| Some((one.name.fit(text)?, one)));
        let (found, one) = fitting.rev().max_by_key(|(found, _)| found.fixed)?;
        Some(one.paths(found.capture))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Alias {
    /// `name` for `paths`, where a `*` is what that of the name is.
    pub(crate) fn new(name: &str, paths: Vec<String>) -> Self {
        Self { name: Wildcard::from(name), paths }
    }

    /// Its paths, with `capture` for each `*`.
    fn paths(&self, capture: &str) -> Vec<String> {
        self.paths
            .iter()
            .map(|path| RelativePath::new(&path.replace('*', capture)).normalize().into_string())
            .collect()
    }
}

impl FromIterator<Alias> for Aliases {
    fn from_iter<I: IntoIterator<Item = Alias>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::{Alias, Aliases};

    fn aliases(all: &[(&str, &[&str])]) -> Aliases {
        let own = |(name, paths): &(&str, &[&str])| {
            Alias::new(name, paths.iter().map(|path| (*path).to_owned()).collect())
        };
        all.iter().map(own).collect()
    }

    #[test]
    fn the_one_that_fixes_most_is_meant() {
        let all = aliases(&[
            ("@/*", &["src/*"]),
            ("@/ui/*", &["ui/*", "old/*/*.js"]),
            ("@/*.js", &["no/*"]),
            ("@", &["a/../b"]),
            ("@/own/*", &[]),
        ]);
        let lead = |text| all.paths(text).map(|paths| paths.join(" "));
        assert_eq!(lead("@/b/c").as_deref(), Some("src/b/c"));
        assert_eq!(lead("@/ui/c").as_deref(), Some("ui/c old/c/c.js"));
        // Of two that fix as much, the first.
        assert_eq!(lead("@/b.js").as_deref(), Some("src/b.js"));
        assert_eq!(lead("@").as_deref(), Some("b"));
        // One that leads nowhere is not one that is not there.
        assert_eq!(lead("@/own/c").as_deref(), Some(""));
        assert_eq!(lead("react"), None);
    }
}
