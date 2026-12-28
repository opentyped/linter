use crate::Path;

/// Where the repository is, as the programs that run in it see it: what the full paths they print start
/// with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Root(String);

impl Root {
    /// `printed`, a path a program that ran in `directory` printed, from the root: one that is relative is from
    /// `directory`, the empty one being `directory` itself, and one that is outside the repository is as it was
    /// printed.
    #[must_use]
    pub(crate) fn locate(&self, printed: &str, directory: &Path) -> Path {
        if !printed.starts_with('/') {
            return directory.join(printed);
        }
        Path::from(path::below(printed, &self.0).unwrap_or(printed))
    }
}

impl From<String> for Root {
    fn from(root: String) -> Self {
        Self(root)
    }
}

#[cfg(test)]
mod tests {
    use super::Root;
    use crate::Path;

    #[test]
    fn locates_what_is_printed() {
        let (root, app) = (Root::from("/home/repo".to_owned()), Path::from("apps/stopslop"));
        assert_eq!(root.locate("src/main.rs", &app), Path::from("apps/stopslop/src/main.rs"));
        assert_eq!(root.locate("/home/repo/apps/a.rs", &app), Path::from("apps/a.rs"));
        assert_eq!(root.locate("/usr/lib/a.rs", &app), Path::from("/usr/lib/a.rs"));
        assert_eq!(root.locate("a.rs", &Path::default()), Path::from("a.rs"));
        assert_eq!(root.locate("", &app), app);
    }
}
