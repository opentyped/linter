use super::Location;

/// Which files a names file is for: all that is below it when it says neither `files` nor
/// `include`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Files it names, when it names some.
    pub files: Option<Vec<Location>>,
    /// Globs of the files it is for, when it says them.
    pub include: Option<Vec<Location>>,
    /// Globs of those it is not for of them, when it says them.
    pub exclude: Option<Vec<Location>>,
}
