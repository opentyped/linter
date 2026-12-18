use std::fmt;

use crate::bindings::opentyped::linter::code;

/// A name as it is written, in its parts: `std::process::Command` is `std`, then `std::process`, then all of
/// it, however the language joins them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    text: String,
    /// Where each part ends: what comes after is in it.
    ends: Vec<usize>,
}

impl Name {
    /// As it is written.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Each of it from the start, the outermost first: `std`, `std::process`, `std::process::Command`.
    pub fn prefixes(&self) -> impl Iterator<Item = &str> {
        self.ends.iter().filter_map(|end| self.text.get(..*end))
    }

    /// Whether `glob` is it, or something it is in: `std::process` is of `std::process::Command`.
    #[must_use]
    pub(crate) fn is(&self, glob: &str) -> bool {
        self.prefixes().any(|prefix| word::matches(glob, prefix))
    }

    /// Whether it is all of something, as `std::io::*`, that `glob` names some of: who reads a name that came
    /// so does not see where it is from.
    #[must_use]
    pub(crate) fn opens(&self, glob: &str) -> bool {
        self.text.strip_suffix('*').is_some_and(|start| word::reaches(glob, start))
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl From<code::Name> for Name {
    fn from(name: code::Name) -> Self {
        Self { text: name.text, ends: name.parts.into_iter().map(|end| end as usize).collect() }
    }
}
