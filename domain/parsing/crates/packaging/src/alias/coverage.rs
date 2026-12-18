//! The files an alias file speaks for.

use relative_path::RelativePath;

use crate::glob::Glob;

/// The files an alias file speaks for: those it lists, and those `include` matches that `exclude`
/// does not; all below it, when it says neither. Paths are from the root.
#[derive(Clone, Debug, Default)]
pub(crate) struct Coverage {
    pub(crate) files: Option<Vec<String>>,
    pub(crate) include: Option<Vec<Glob>>,
    pub(crate) exclude: Option<Vec<Glob>>,
}

impl Coverage {
    /// Whether it covers the file at `path`, when it is of a file in `directory`.
    pub(crate) fn covers(&self, directory: &str, path: &str) -> bool {
        if self.files.iter().flatten().any(|file| file == path) {
            return true;
        }
        let included = match &self.include {
            Some(include) => include.iter().any(|glob| glob.matches(path)),
            None => self.files.is_none() && RelativePath::new(path).starts_with(directory),
        };
        let excluded = self.exclude.iter().flatten().any(|glob| glob.matches(path));
        included && !excluded
    }
}
