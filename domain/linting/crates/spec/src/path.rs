use std::fmt::{self, Display, Formatter};

use relative_path::RelativePath;

/// A place in the repository from its root, its names apart by `/`; the empty path is the root.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Path(String);

impl Path {
    /// The directories it is in, the shortest first.
    pub(crate) fn directories(&self) -> impl Iterator<Item = Self> {
        let above = RelativePath::new(&self.0).ancestors().skip(1).map(RelativePath::as_str);
        let mut above: Vec<Self> = above.filter(|it| !it.is_empty()).map(Self::from).collect();
        above.reverse();
        above.into_iter()
    }

    /// What it is below `directory`, one it is in; nothing when it is not in it, or is it.
    #[must_use]
    pub(crate) fn below(&self, directory: &Self) -> Option<Self> {
        path::below(&self.0, &directory.0).map(Self::from)
    }

    /// `path`, which is from here, from the root.
    #[must_use]
    pub(crate) fn join(&self, path: &Self) -> Self {
        Self(RelativePath::new(&self.0).join(&path.0).into_string())
    }

    /// It less the ending of its last name: `a/b.tar.gz` is `a/b.tar`, and `.gitignore` has none.
    #[must_use]
    pub(crate) fn stem(&self) -> Self {
        let ending = RelativePath::new(&self.0).extension();
        let stem = ending.and_then(|ending| self.0.strip_suffix(ending)?.strip_suffix('.'));
        Self::from(stem.unwrap_or(&self.0))
    }

    /// Whether it is the root.
    #[must_use]
    pub(crate) fn is_root(&self) -> bool {
        self.0.is_empty()
    }

    /// It as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<&str> for Path {
    fn from(text: &str) -> Self {
        Self(text.to_owned())
    }
}

impl From<Path> for String {
    fn from(path: Path) -> Self {
        path.0
    }
}

impl Display for Path {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Path;

    #[test]
    fn a_path_is_parted_by_its_names() {
        let path = Path::from("a/b/c.tar.gz");
        let directories: Vec<String> = path.directories().map(String::from).collect();
        assert_eq!(directories, ["a", "a/b"]);
        assert_eq!(path.below(&Path::from("a")).map(String::from).as_deref(), Some("b/c.tar.gz"));
        assert_eq!(path.below(&Path::from("a/b/c.tar.gz")), None);
        assert_eq!(path.stem().as_str(), "a/b/c.tar");
        assert_eq!(Path::from(".gitignore").stem().as_str(), ".gitignore");
        assert_eq!(Path::default().join(&path), path);
    }
}
