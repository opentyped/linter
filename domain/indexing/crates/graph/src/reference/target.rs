//! Where a name leads.

use lang::DeclarationId;

use super::{Origin, Outside};

use crate::FileId;

/// Where a name leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A declaration of the project.
    Declaration {
        /// Which.
        id: DeclarationId,
        /// The file it is reached in: its own, or one that passes it on.
        file: FileId,
        /// What a module that passes on what is outside the project passes on: one of these.
        origins: Vec<Origin>,
    },
    /// A file of the project, and no declaration in it.
    File {
        /// The file named by the caller.
        file: FileId,
        /// The implementation file when all possible overloads are declared together.
        defined: Option<FileId>,
        /// What it passes on from outside the project, where it does: one of these.
        origins: Vec<Origin>,
    },
    /// All of something that is in these files, as a namespace: which of them, the name does not
    /// say.
    Several(Vec<FileId>),
    /// In a package from outside the project that its manifest names.
    External(String),
    /// Of what the language has itself: the root of it that is named, as `std`.
    Library(String),
    /// Not known: code that is generated, a mistake.
    Unknown,
}

impl Target {
    /// The declaration it is, when it is one.
    #[must_use]
    pub const fn declaration(&self) -> Option<DeclarationId> {
        if let Self::Declaration { id, .. } = self { Some(*id) } else { None }
    }

    /// The file it is in, or that passes it on, when it is one.
    #[must_use]
    pub const fn file(&self) -> Option<FileId> {
        match self {
            Self::Declaration { file, .. } | Self::File { file, .. } => Some(*file),
            _ => None,
        }
    }

    /// What it is outside the project, where a file of it only passes that on: one of these.
    #[must_use]
    pub fn origins(&self) -> &[Origin] {
        match self {
            Self::Declaration { origins, .. } | Self::File { origins, .. } => origins,
            _ => &[],
        }
    }
}

impl From<Outside> for Target {
    fn from(outside: Outside) -> Self {
        match outside {
            Outside::External(name) => Self::External(name),
            Outside::Library(name) => Self::Library(name),
            Outside::Unknown => Self::Unknown,
        }
    }
}
