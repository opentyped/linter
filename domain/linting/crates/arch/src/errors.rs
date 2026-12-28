use std::fmt::{self, Display, Formatter};
use std::io::{self, ErrorKind};

use anyhow::Error;
use error::{Error as Failure, Kind};

/// Stable diagnostic reason when no architecture specification was found.
pub const MISSING_SPEC: &str = "missing_spec";

/// A spec mistake is already a caller-facing diagnostic with a line number.
#[must_use]
pub fn invalid_spec(mistake: spec::Mistake) -> Error {
    let message = Kind::InvalidArgument.message(mistake.to_string());
    Error::new(mistake).context(message)
}

/// Give unclassified library errors a recovery action without hiding an earlier decision.
pub(crate) fn classify(error: Error, kind: Kind, message: &str) -> Error {
    if error.is::<Failure>() {
        return error;
    }
    let kind = error.downcast_ref::<io::Error>().and_then(io_kind).unwrap_or(kind);
    if kind == Kind::Internal {
        return error;
    }
    error.context(kind.message(message))
}

fn io_kind(error: &io::Error) -> Option<Kind> {
    Some(match error.kind() {
        ErrorKind::PermissionDenied => Kind::PermissionDenied,
        ErrorKind::NotFound => Kind::NotFound,
        ErrorKind::InvalidData => Kind::InvalidArgument,
        ErrorKind::AlreadyExists => Kind::AlreadyExists,
        ErrorKind::TimedOut | ErrorKind::WouldBlock => Kind::Unavailable,
        ErrorKind::IsADirectory | ErrorKind::NotADirectory => Kind::FailedPrecondition,
        _ => return None,
    })
}

pub(crate) fn directory_error(error: Error) -> Error {
    classify(error, Kind::Internal, "cannot access the project directory")
}

/// That there is no lock of a spec's very text, and why: checking it waits for `stopslop lock`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoLock {
    /// There is no stored lock.
    Missing,
    /// The lock is of another text: the spec changed since.
    Changed,
}

impl NoLock {
    /// Explain how to restore the required lock while retaining the reason.
    #[must_use]
    pub fn failure(self) -> Error {
        Error::new(self).context(Kind::FailedPrecondition.message(self.to_string()))
    }
}

/// What who asks is told, with what to do.
impl Display for NoLock {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Missing => "there is no architecture lock: run `stopslop lock`",
            Self::Changed => {
                "stopslop.spec changed since it was locked: run `stopslop lock` if it is meant"
            }
        })
    }
}

/// It stops a check.
impl std::error::Error for NoLock {}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::anyhow;

    #[test]
    fn lock_guidance() {
        for reason in [NoLock::Missing, NoLock::Changed] {
            let failure = Failure::from(reason.failure());
            assert_eq!(failure.kind, Kind::FailedPrecondition);
            assert!(failure.message.contains("stopslop lock"));
        }
    }

    #[test]
    fn spec_location() -> anyhow::Result<()> {
        use anyhow::Context as _;
        let error =
            crate::finished("\nundeclared\n").err().context("accepted an undeclared rule")?;
        let failure = Failure::from(error);
        assert_eq!(failure.kind, Kind::InvalidArgument);
        assert!(failure.message.contains("stopslop.spec:2"));
        assert!(failure.message.contains("stopslop add undeclared"));
        Ok(())
    }

    #[test]
    fn known_and_private() {
        let known = anyhow!("private details").context(Kind::Aborted.message("retry"));
        let failure = Failure::from(classify(known, Kind::Unavailable, "offline"));
        assert_eq!(failure.kind, Kind::Aborted);
        assert_eq!(failure.message, "retry");
        let unknown = directory_error(anyhow!("private details"));
        assert_eq!(Failure::from(unknown).kind, Kind::Internal);
    }
}
