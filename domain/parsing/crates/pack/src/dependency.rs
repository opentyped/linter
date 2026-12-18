pub use crate::guest::bindings::opentyped::packages::manifests::{
    Dependency, Name, Purpose, Source,
};

use crate::{Line, Requirement};

impl Dependency {
    /// `package`, needed at `line`, from the registry, its versions not said, and called by its
    /// name.
    #[must_use]
    pub fn on(package: &str, line: Line) -> Self {
        Self {
            package: package.to_owned(),
            called: Name::Own(package.to_owned()),
            line: line.into(),
            requirement: Requirement::Unsaid,
            purpose: None,
            optional: false,
            source: Source::Registry,
            inherited: None,
        }
    }
}
