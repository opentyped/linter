//! Which of some files a rule looks at.

mod glob;
mod selection;

use glob::Glob;
pub use selection::Selection;

use crate::{Finding, Path};

/// Which of some files a rule looks at: globs of paths joined by `|`, or all of them.
#[derive(Clone, Debug, Default)]
pub struct Filter(Option<String>);

impl Filter {
    /// Those of `paths` that one of its globs takes, in their order; and for each glob that is no path or takes
    /// none of them, what is wrong with the spec.
    #[must_use]
    pub fn select(&self, paths: &[Path]) -> Selection {
        let Some(globs) = &self.0 else {
            return Selection { paths: paths.to_vec(), findings: Vec::new() };
        };
        let (mut taking, mut findings) = (Vec::new(), Vec::new());
        for text in globs.split('|').map(str::trim) {
            match text.parse::<Glob>() {
                Ok(glob) if paths.iter().any(|path| glob.matches(path)) => taking.push(glob),
                Ok(glob) => findings.push(unmatched(&glob, paths)),
                Err(why) => findings.push(Finding::of_spec(format!("`{text}` is no path: {why}"))),
            }
        }
        let taken = paths.iter().filter(|path| taking.iter().any(|glob| glob.matches(path)));
        Selection { paths: taken.cloned().collect(), findings }
    }
}

/// That `glob` takes none of `paths`: where it would in every directory, that is what was meant.
fn unmatched(glob: &Glob, paths: &[Path]) -> Finding {
    let found = Finding::unmatched(&glob.to_string());
    let anywhere =
        glob.anywhere().filter(|anywhere| paths.iter().any(|path| anywhere.matches(path)));
    match anywhere {
        Some(anywhere) => found.hint(format!("`{anywhere}` is in every directory")),
        None => found,
    }
}

impl From<Option<String>> for Filter {
    fn from(globs: Option<String>) -> Self {
        Self(globs)
    }
}
