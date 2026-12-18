use super::Named;
use crate::{Path, bindings::opentyped::linter::code};

/// Where a name leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A file of the project.
    File(Path),
    /// All of something that is in several files of the project, as a namespace: one file for each innermost
    /// instance it is in. Only what holds for every one of them is certain.
    Namespace(Vec<Path>),
    /// A package from outside the project, that its manifest names.
    Package(String),
    /// What the language has itself.
    Library,
    /// Nowhere that is known: nothing should be concluded.
    Unknown,
}

impl Target {
    /// The files of the project it leads to: one, or one of each instance; none for what is outside.
    #[must_use]
    pub fn files(&self) -> &[Path] {
        match self {
            Self::File(file) => std::slice::from_ref(file),
            Self::Namespace(files) => files,
            Self::Package(_) | Self::Library | Self::Unknown => &[],
        }
    }

    /// The package from outside it leads to.
    #[must_use]
    pub fn package(&self) -> Option<&str> {
        if let Self::Package(name) = self { Some(name) } else { None }
    }

    /// Whether it leads into the project.
    #[must_use]
    pub(crate) const fn in_project(&self) -> bool {
        matches!(self, Self::File(_) | Self::Namespace(_))
    }
}

/// A glob names the package from outside it leads to.
impl Named for Target {
    fn is_named(&self, glob: &str) -> bool {
        self.package().is_some_and(|package| package.is_named(glob))
    }
}

impl From<code::Target> for Target {
    fn from(target: code::Target) -> Self {
        let paths = |paths: Vec<String>| paths.into_iter().map(Path::from).collect();
        match target {
            code::Target::File(path) => Self::File(Path::from(path)),
            code::Target::Several(paths_) => Self::Namespace(paths(paths_)),
            code::Target::External(name) => Self::Package(name),
            code::Target::Library(_) => Self::Library,
            code::Target::Unknown => Self::Unknown,
        }
    }
}
