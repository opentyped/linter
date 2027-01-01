//! Which of some files a rule looks at.

use path::Glob;

use crate::{Finding, Path};

/// Which of some files a rule looks at: globs of paths joined by `|`, or all of them. A glob that is no path
/// takes nothing, and is a fault of the spec.
#[derive(Clone, Debug)]
pub struct Filter(Option<Vec<Result<Glob, Finding>>>);

impl Filter {
    /// Those of `paths` that one of its globs takes, in their order: all of them, when it has none.
    pub fn select<'a>(&'a self, paths: &'a [Path]) -> impl Iterator<Item = &'a Path> {
        paths.iter().filter(|path| self.takes(path))
    }

    /// Whether one of its globs takes `path`, or it has none.
    fn takes(&self, path: &Path) -> bool {
        let Some(globs) = &self.0 else { return true };
        globs.iter().flatten().any(|glob| glob.matches(path.text()))
    }

    /// What is wrong with the spec, in the order written: each of its globs that is no path, or takes none of
    /// `paths`.
    #[must_use]
    pub fn faults(&self, paths: &[Path]) -> Vec<Finding> {
        let globs = self.0.iter().flatten();
        globs
            .filter_map(|glob| match glob {
                Ok(glob) => unmatched(glob, paths),
                Err(fault) => Some(fault.clone()),
            })
            .collect()
    }
}

/// Suggest a recursive search only when a bare pattern matches a file farther down.
fn unmatched(glob: &Glob, paths: &[Path]) -> Option<Finding> {
    let matches = |pattern: &Glob| paths.iter().any(|path| pattern.matches(path.text()));
    if matches(glob) {
        return None;
    }
    let text = glob.as_str();
    let found = Finding::unmatched(text);
    if !text.contains('/')
        && let Ok(recursive) = format!("**/{text}").parse::<Glob>()
        && matches(&recursive)
    {
        return Some(found.hint(format!("`{recursive}` is in every directory")));
    }
    Some(found)
}

/// Its globs, each trimmed; none takes all.
impl From<Option<String>> for Filter {
    fn from(globs: Option<String>) -> Self {
        let read = |text: &str| crate::path::parse_glob(text).map_err(Finding::of_spec);
        Self(globs.map(|globs| globs.split('|').map(str::trim).map(read).collect()))
    }
}

#[cfg(test)]
mod tests {
    use super::Filter;
    use crate::{Finding, Path};

    #[test]
    fn takes_what_a_glob_takes_and_tells_each_that_takes_nothing() {
        let paths = [Path::from("src/lib.rs"), Path::from("src/a.rs")];
        let filter = Filter::from(Some("src/lib.rs | lib.rs | [".to_owned()));
        assert_eq!(filter.select(&paths).collect::<Vec<_>>(), [&paths[0]]);
        let anywhere = Finding::unmatched("lib.rs").hint("`**/lib.rs` is in every directory");
        let faults = filter.faults(&paths);
        let parse_error = "[".parse::<path::Glob>().unwrap_err();
        let invalid = Finding::of_spec(format!("`[` is no path: {parse_error}"));
        assert_eq!(faults, [anywhere, invalid]);
        assert_eq!(Filter::from(None).select(&paths).count(), 2);
    }
}
