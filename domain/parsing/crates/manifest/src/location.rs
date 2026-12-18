//! Where an alias file says something is.

use word::path::along;

use crate::pack::mapper::opentyped::packages::mappings;

/// A path an alias file writes, as it is written: from the file that writes it, or from the file
/// that asks, which may be one that extends it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Location {
    Writer { directory: String, text: String },
    Asker(String),
}

impl Location {
    /// What `location` says, written in a file in `directory`.
    pub(crate) fn new(directory: &str, location: &mappings::Location) -> Self {
        match location {
            mappings::Location::File(text) => {
                Self::Writer { directory: directory.into(), text: text.clone() }
            }
            mappings::Location::Asker(text) => Self::Asker(text.clone()),
        }
    }

    /// The path from the root, asked by a file in `asker`.
    pub(crate) fn at(&self, asker: &str) -> String {
        match self {
            Self::Writer { directory, text } => along(directory, text),
            Self::Asker(text) => along(asker, text),
        }
    }

    /// The same, where what the writer says is from `base` instead.
    pub(crate) fn from(&self, base: &str, asker: &str) -> String {
        match self {
            Self::Writer { text, .. } => along(base, text),
            Self::Asker(text) => along(asker, text),
        }
    }
}
