//! Where something is in the repository, and the globs that take it.

use std::fmt;

use path::Glob;
use relative_path::RelativePath;

/// Where something is in the repository: its names from the root, `/` between them. The root is the empty
/// path.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Path(String);

impl Path {
    /// As it is written.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.0
    }

    /// Whether it is the root's, the empty path.
    #[must_use]
    pub(crate) fn is_root(&self) -> bool {
        self.0.is_empty()
    }

    /// The last of its names: `lib.rs` of `src/lib.rs`.
    #[must_use]
    pub fn name(&self) -> &str {
        RelativePath::new(&self.0).file_name().unwrap_or_default()
    }

    /// The directory it is in: the root, for what is in the root.
    #[must_use]
    pub fn parent(&self) -> Self {
        Self(path::directory(&self.0).to_owned())
    }

    /// `path`, written from here, from the root: itself, when `path` is empty.
    #[must_use]
    pub fn join(&self, path: &str) -> Self {
        if path.is_empty() {
            return self.clone();
        }
        Self(RelativePath::new(&self.0).join(path).into_string())
    }

    /// Where it is from `directory`, when it is inside it: `src/lib.rs` in `app` of `app/src/lib.rs`.
    #[must_use]
    pub fn inside(&self, directory: &Self) -> Option<&str> {
        path::below(&self.0, &directory.0)
    }
}

/// The glob of paths `text` writes, or that it is no path, and why: one sentence of the spec.
pub(crate) fn read(text: &str) -> Result<Glob, String> {
    text.parse().map_err(|why| format!("`{text}` is no path: {why}"))
}

impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for Path {
    fn from(path: &str) -> Self {
        Self(path.to_owned())
    }
}

impl From<String> for Path {
    fn from(path: String) -> Self {
        Self(path)
    }
}

#[cfg(test)]
mod tests {
    use super::Path;

    #[test]
    fn is_read_name_by_name() {
        let path = Path::from("app/src/lib.rs");
        assert_eq!((path.name(), path.parent().text()), ("lib.rs", "app/src"));
        assert_eq!(Path::default().join("app").join("src"), Path::from("app/src"));
        assert_eq!(path.inside(&Path::from("app")), Some("src/lib.rs"));
        assert_eq!(path.inside(&Path::from("ap")), None);
        assert_eq!(path.inside(&Path::default()), Some("app/src/lib.rs"));
    }
}
