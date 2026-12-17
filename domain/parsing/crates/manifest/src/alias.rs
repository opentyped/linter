//! Names that stand for others: `@/*` for `src/*`, `./icons/*` for `./dist/icons/*.js`.

use word::path::along;

use crate::pattern::Pattern;

/// A name, and what it stands for: paths from the root, the first that is there counts.
#[derive(Clone, Debug)]
pub(crate) struct Alias {
    name: Pattern,
    paths: Vec<String>,
}

/// Aliases that are looked through together.
#[derive(Clone, Debug, Default)]
pub(crate) struct Aliases(Vec<Alias>);

impl Alias {
    /// `name` for `paths`, where a `*` is what that of the name is.
    pub(crate) fn new(name: &str, paths: Vec<String>) -> Self {
        Self { name: Pattern::new(name), paths }
    }
}

impl Aliases {
    /// Where the one that says most of `text` leads, of two that say as much the first: nothing when
    /// none is for it, and nowhere when one says so.
    pub(crate) fn lead(&self, text: &str) -> Option<Vec<String>> {
        let fitting = self.0.iter().filter_map(|one| Some((one.name.fits(text)?, one)));
        let (fit, one) = fitting.rev().max_by_key(|(fit, _)| fit.length)?;
        Some(one.paths.iter().map(|path| along("", &path.replace('*', fit.rest))).collect())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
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
    fn the_one_that_says_most_is_meant() {
        let all = aliases(&[
            ("@/*", &["src/*"]),
            ("@/ui/*", &["ui/*", "old/*/*.js"]),
            ("@/*.js", &["no/*"]),
            ("@", &["a/../b"]),
            ("@/own/*", &[]),
        ]);
        let lead = |text| all.lead(text).map(|paths| paths.join(" "));
        assert_eq!(lead("@/b/c").as_deref(), Some("src/b/c"));
        assert_eq!(lead("@/ui/c").as_deref(), Some("ui/c old/c/c.js"));
        // Of two that say as much, the first.
        assert_eq!(lead("@/b.js").as_deref(), Some("src/b.js"));
        assert_eq!(lead("@").as_deref(), Some("b"));
        // One that leads nowhere is not one that is not there.
        assert_eq!(lead("@/own/c").as_deref(), Some(""));
        assert_eq!(lead("react"), None);
    }
}
