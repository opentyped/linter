//! Which of some files a rule looks at.

mod glob;

use glob::Glob;

use crate::{Finding, Path};

/// Which of some files a rule looks at: globs of paths joined by `|`, or all of them. A glob that is no path
/// takes nothing, and is what is wrong with the spec.
#[derive(Clone, Debug, Default)]
pub struct Filter(Option<Vec<Result<Glob, Finding>>>);

impl Filter {
    /// Those of `paths` that one of its globs takes, in their order: all of them, when it has none.
    pub fn select<'a>(&'a self, paths: &'a [Path]) -> impl Iterator<Item = &'a Path> {
        paths.iter().filter(|path| self.takes(path))
    }

    /// Whether one of its globs takes `path`, or it has none.
    fn takes(&self, path: &Path) -> bool {
        let Some(globs) = &self.0 else { return true };
        globs.iter().flatten().any(|glob| glob.matches(path))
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

/// That `glob` takes none of `paths`, when it does not: where it would in every directory, that is what was
/// meant.
fn unmatched(glob: &Glob, paths: &[Path]) -> Option<Finding> {
    if paths.iter().any(|path| glob.matches(path)) {
        return None;
    }
    let found = Finding::unmatched(&glob.to_string());
    let anywhere =
        glob.anywhere().filter(|anywhere| paths.iter().any(|path| anywhere.matches(path)));
    Some(match anywhere {
        Some(anywhere) => found.hint(format!("`{anywhere}` is in every directory")),
        None => found,
    })
}

/// Its globs, each trimmed; none takes all.
impl From<Option<String>> for Filter {
    fn from(globs: Option<String>) -> Self {
        let read = |text: &str| {
            text.parse::<Glob>()
                .map_err(|why| Finding::of_spec(format!("`{text}` is no path: {why}")))
        };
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
        assert_eq!((faults.len(), &faults[0]), (2, &anywhere));
        assert_eq!(Filter::from(None).select(&paths).count(), 2);
    }
}
