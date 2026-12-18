use std::fmt;

/// A place in the repository, counted from its root and held without a trailing `/`: the root is `.`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Path(String);

/// What the root is called.
const ROOT: &str = ".";

impl Path {
    /// Whether it is the root.
    pub(crate) fn is_root(&self) -> bool {
        self.0 == ROOT
    }

    /// The directory it is in: the root is in itself.
    pub(crate) fn parent(&self) -> Self {
        Self::from(self.0.rsplit_once('/').map_or(ROOT, |(parent, _)| parent))
    }

    /// What is at `relative` in it.
    pub(crate) fn join(&self, relative: &str) -> Self {
        if self.is_root() { Self::from(relative) } else { Self(format!("{}/{relative}", self.0)) }
    }
}

impl From<&str> for Path {
    fn from(text: &str) -> Self {
        let text = text.trim_end_matches('/');
        Self(if text.is_empty() { ROOT } else { text }.to_owned())
    }
}

impl AsRef<std::path::Path> for Path {
    fn as_ref(&self) -> &std::path::Path {
        std::path::Path::new(&self.0)
    }
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
