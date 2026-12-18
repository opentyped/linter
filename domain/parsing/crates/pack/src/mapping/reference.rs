use crate::Path;

/// Another names file, by the names it may have: the first that is there is the one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reference {
    /// Beside the file that names it.
    Beside(Vec<Path>),
    /// In a package, by the package's name and the path in it.
    Package(Vec<String>),
}
