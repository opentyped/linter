//! Where a name leads.

use word::path::along;

/// What a name stands for: paths from the root, of which the first that is there counts, or
/// nowhere, which is not the same as no name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lead {
    /// To one of these, never none.
    To(Vec<String>),
    /// To nothing of the project.
    Nowhere,
}

impl Lead {
    /// The same, with `capture` for each `*`.
    pub(crate) fn with(&self, capture: &str) -> Self {
        match self {
            Self::To(paths) => {
                Self::To(paths.iter().map(|path| along("", &path.replace('*', capture))).collect())
            }
            Self::Nowhere => Self::Nowhere,
        }
    }

    /// The paths, none when nowhere.
    pub(crate) fn paths(self) -> Vec<String> {
        match self {
            Self::To(paths) => paths,
            Self::Nowhere => Vec::new(),
        }
    }
}

impl From<Vec<String>> for Lead {
    fn from(paths: Vec<String>) -> Self {
        if paths.is_empty() { Self::Nowhere } else { Self::To(paths) }
    }
}
