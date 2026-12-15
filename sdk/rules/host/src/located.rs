use graph::File;
use spec::Located;

/// `file`, as layers see it.
#[must_use]
pub fn located(file: &File) -> Located<'_> {
    let joined = file.language.as_ref().is_some_and(|language| language.joins());
    Located { path: &file.path, joined }
}
