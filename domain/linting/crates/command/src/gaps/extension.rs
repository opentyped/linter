use std::fmt::{self, Display, Formatter};

use relative_path::RelativePath;

/// What a file's name ends in: its extension, with the dot before it, `.ts`; its whole name when it has none,
/// `Makefile`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Extension<'a>(&'a str);

impl<'a> From<&'a str> for Extension<'a> {
    /// That of the file at `path`.
    fn from(path: &'a str) -> Self {
        let path = RelativePath::new(path);
        let name = path.file_name().unwrap_or_default();
        // The extension is the end of the name, and the dot is just before it.
        Self(path.extension().map_or(name, |extension| &name[name.len() - extension.len() - 1..]))
    }
}

impl Display for Extension<'_> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Extension;

    #[test]
    fn is_from_the_last_dot_or_the_whole_name() {
        let extension = |path| Extension::from(path).to_string();
        assert_eq!(extension("a/b.tar.gz"), ".gz");
        assert_eq!(extension("Makefile"), "Makefile");
        assert_eq!(extension("a/.gitignore"), ".gitignore");
        assert_eq!(extension("a."), ".");
    }
}
