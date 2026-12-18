use std::slice::Iter;

use crate::{path::Path, pattern::Pattern};

/// The paths of one line of a spec, as patterns.
#[derive(Clone, Debug)]
pub struct Patterns(Vec<Pattern>);

impl Patterns {
    /// `texts` as patterns.
    ///
    /// # Errors
    ///
    /// That the first that is no pattern is none.
    pub fn read<'a>(texts: impl IntoIterator<Item = &'a str>) -> Result<Self, String> {
        let read =
            |text| Pattern::read(text).ok_or_else(|| format!("`{text}` is not a path pattern"));
        texts.into_iter().map(read).collect::<Result<_, _>>().map(Self)
    }

    /// Each, in order.
    pub fn iter(&self) -> Iter<'_, Pattern> {
        self.0.iter()
    }

    /// Whether one of them matches `path`.
    #[must_use]
    pub fn holds(&self, path: &Path) -> bool {
        self.0.iter().any(|pattern| pattern.matches(path))
    }

    /// Whether one of them is `path` as it is written, and not only a pattern that matches it.
    #[must_use]
    pub fn names(&self, path: &Path) -> bool {
        self.0.iter().any(|pattern| pattern.as_str() == path.as_str())
    }

    /// Those that match none of `paths`, as written.
    #[must_use]
    pub fn unmatched(&self, paths: &[Path]) -> Vec<&Pattern> {
        self.0.iter().filter(|pattern| !paths.iter().any(|path| pattern.matches(path))).collect()
    }
}

impl<'a> IntoIterator for &'a Patterns {
    type Item = &'a Pattern;
    type IntoIter = Iter<'a, Pattern>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
