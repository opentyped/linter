use error::{Classify, Details, Kind};
use std::fmt;

#[derive(Debug, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub(super) enum Refusal {
    AlreadyActive { run: i64 },
    RunComplete { run: i64 },
    StalePosition { run: i64, expected: usize, position: usize },
    Required(String),
    Approval { run: i64, position: usize },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RunComplete { .. } => f.write_str("run is already complete"),
            Self::StalePosition { expected, position, .. } => {
                write!(f, "expected position {expected}, got {position}. Refresh workflow_status")
            }
            Self::AlreadyActive { .. } => {
                f.write_str("already active. Read workflow_status before continuing")
            }
            Self::Required(task) => write!(f, "{task} is required for setup"),
            Self::Approval { run, position } => write!(
                f,
                "only a person can approve in the UI or with linter workflow approve {run} {position}"
            ),
        }
    }
}

impl std::error::Error for Refusal {}

impl Classify for Refusal {
    fn kind(&self) -> Kind {
        match self {
            Self::AlreadyActive { .. } | Self::StalePosition { .. } => Kind::Aborted,
            Self::RunComplete { .. } | Self::Required(_) => Kind::FailedPrecondition,
            Self::Approval { .. } => Kind::PermissionDenied,
        }
    }

    fn reason(&self) -> Option<&'static str> {
        match self {
            Self::Required(_) | Self::Approval { .. } => None,
            _ => Some(self.into()),
        }
    }

    fn details(&self) -> Details {
        let mut details = Details::default();
        let run = match self {
            Self::AlreadyActive { run } | Self::RunComplete { run } => run,
            Self::StalePosition { run, expected, .. } => {
                details.metadata.insert("expected".into(), expected.to_string());
                run
            }
            Self::Required(_) | Self::Approval { .. } => return details,
        };
        details.metadata.insert("run".into(), run.to_string());
        details
    }
}
