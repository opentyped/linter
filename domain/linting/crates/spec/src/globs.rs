use std::slice::Iter;

use path::Glob;

use crate::path::Path;

/// The paths of one line of a spec, as globs.
#[derive(Clone, Debug)]
pub struct Globs(Vec<Glob>);

impl Globs {
    /// `texts` as globs.
    ///
    /// # Errors
    ///
    /// When one is no glob: the first of them.
    pub(crate) fn read<'a>(texts: impl IntoIterator<Item = &'a str>) -> Result<Self, String> {
        let read =
            |text: &str| text.parse().ok().ok_or_else(|| format!("`{text}` is not a path pattern"));
        texts.into_iter().map(read).collect::<Result<_, _>>().map(Self)
    }

    /// Each, in order.
    pub(crate) fn iter(&self) -> Iter<'_, Glob> {
        self.0.iter()
    }

    /// Whether one of them matches `path`.
    #[must_use]
    pub fn holds(&self, path: &Path) -> bool {
        self.0.iter().any(|glob| glob.matches(path.as_str()))
    }

    /// Whether one of them is `path` as it is written, and not only a glob that matches it.
    #[must_use]
    pub fn names(&self, path: &Path) -> bool {
        self.0.iter().any(|glob| glob.as_str() == path.as_str())
    }

    /// Those that match none of `paths`, as written.
    #[must_use]
    pub fn unused(&self, paths: &[Path]) -> Vec<&Glob> {
        self.0.iter().filter(|glob| !paths.iter().any(|path| glob.matches(path.as_str()))).collect()
    }
}

impl<'a> IntoIterator for &'a Globs {
    type Item = &'a Glob;
    type IntoIter = Iter<'a, Glob>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
