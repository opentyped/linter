//! A path an alias file writes, and what it is from.

use relative_path::RelativePath;

use crate::pack::contract;

/// A path an alias file writes, as it is written: from the file that writes it, or from the file
/// that asks, which may be one that extends it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Path {
    Writer { directory: String, text: String },
    Asker(String),
}

impl Path {
    /// What `location` says, written in a file in `directory`.
    pub(crate) fn new(directory: &str, location: &contract::aliases::Location) -> Self {
        match location {
            contract::aliases::Location::Writer(text) => {
                Self::Writer { directory: directory.into(), text: text.clone() }
            }
            contract::aliases::Location::Asker(text) => Self::Asker(text.clone()),
        }
    }

    /// The path from the root, asked by a file in `asker`.
    pub(crate) fn at(&self, asker: &str) -> String {
        match self {
            Self::Writer { directory, text } => {
                RelativePath::new(directory).join_normalized(text).into_string()
            }
            Self::Asker(text) => RelativePath::new(asker).join_normalized(text).into_string(),
        }
    }

    /// The same, where what the writer says is from `base` instead.
    pub(crate) fn rebased(&self, base: &str, asker: &str) -> String {
        match self {
            Self::Writer { text, .. } => {
                RelativePath::new(base).join_normalized(text).into_string()
            }
            Self::Asker(text) => RelativePath::new(asker).join_normalized(text).into_string(),
        }
    }
}
