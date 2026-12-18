//! Names that are looked through together.

use crate::{lead::Lead, mapping::Mapping};

/// Mappings, in the order they are preferred where two fit as well.
#[derive(Clone, Debug, Default)]
pub(crate) struct Mappings(Vec<Mapping>);

impl Mappings {
    /// Where the one that fixes most of `text` leads, of two that fix as much the first; none
    /// when none is for it.
    pub(crate) fn lead(&self, text: &str) -> Option<Lead> {
        let fitting = self.0.iter().filter_map(|one| Some((one.name.fit(text)?, one)));
        let (fit, one) = fitting.rev().max_by_key(|(fit, _)| fit.fixed)?;
        Some(one.lead.with(fit.capture))
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl FromIterator<Mapping> for Mappings {
    fn from_iter<I: IntoIterator<Item = Mapping>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::Mappings;
    use crate::mapping::Mapping;

    fn mappings(all: &[(&str, &[&str])]) -> Mappings {
        let own = |(name, paths): &(&str, &[&str])| {
            Mapping::new(name, paths.iter().map(|path| (*path).to_owned()).collect())
        };
        all.iter().map(own).collect()
    }

    #[test]
    fn the_one_that_fixes_most_is_meant() {
        let all = mappings(&[
            ("@/*", &["src/*"]),
            ("@/ui/*", &["ui/*", "old/*/*.js"]),
            ("@/*.js", &["no/*"]),
            ("@", &["a/../b"]),
            ("@/own/*", &[]),
        ]);
        let lead = |text| all.lead(text).map(|lead| lead.paths().join(" "));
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
