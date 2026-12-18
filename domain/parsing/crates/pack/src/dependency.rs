mod called;
mod purpose;
mod source;

pub use called::Called;
pub use purpose::Purpose;
pub use source::Source;

use crate::{Line, Range, Stated};

/// A package a manifest names as needed, at a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// What manifests call it.
    pub package: String,
    /// What code calls it.
    pub called: Called,
    /// Where the manifest names it.
    pub line: Line,
    /// The versions it takes.
    pub requirement: Stated<Range>,
    /// What it is for: as inherited when it is not said, or else for use.
    pub purpose: Option<Purpose>,
    /// Whether it is there only when who takes the package asks for it, as one of its options.
    pub optional: bool,
    /// Where its package is taken from.
    pub source: Source,
}

impl Dependency {
    /// `package`, needed at `line`, from the registry, its versions not said, and called by its
    /// name.
    #[must_use]
    pub fn on(package: &str, line: Line) -> Self {
        Self {
            package: package.to_owned(),
            called: Called::Package(package.to_owned()),
            line,
            requirement: Stated::Unsaid,
            purpose: None,
            optional: false,
            source: Source::Registry,
        }
    }
}
