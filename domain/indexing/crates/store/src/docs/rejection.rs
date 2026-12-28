use error::{Classify, Error, Kind};
use std::fmt;

/// Stable reasons shared by the editor, CLI and MCP.
#[derive(Debug, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub(super) enum Rejection {
    MissingFolder,
    MissingRevision,
    StaleRevision,
    UnexpectedRevision,
    UncorrectedDocument,
}

impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::MissingFolder => "folder is empty or missing",
            Self::MissingRevision => {
                "revision required for existing document. Read it first or choose a different ID"
            }
            Self::StaleRevision => "outdated revision, read the document again",
            Self::UnexpectedRevision => "unexpected revision for new document",
            Self::UncorrectedDocument => "correct the document when tracked files change",
        })
    }
}

impl std::error::Error for Rejection {}

impl Classify for Rejection {
    fn kind(&self) -> Kind {
        match self {
            Self::MissingFolder => Kind::NotFound,
            Self::MissingRevision => Kind::AlreadyExists,
            Self::StaleRevision => Kind::Aborted,
            Self::UnexpectedRevision | Self::UncorrectedDocument => Kind::FailedPrecondition,
        }
    }

    fn reason(&self) -> Option<&'static str> {
        Some(self.into())
    }
}

impl Rejection {
    pub(super) fn document(self, id: &str) -> Error {
        Error::from(self).with("id", id)
    }
}
