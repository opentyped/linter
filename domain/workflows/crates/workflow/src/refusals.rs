use error::{Classify, Details, Kind};
use std::fmt;

/// Invalid run identifiers use the field name from the caller's contract.
#[must_use]
pub fn invalid_run_id(field: &str) -> error::Error {
    error::Error::invalid_argument("expected a positive run ID")
        .field(field, "must be a positive integer")
}

#[derive(Debug, strum::IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub(super) enum Refusal {
    EmptyHistory,
    MissingRun { run: i64, latest: Option<i64> },
    AlreadyActive { run: i64 },
    RunComplete { run: i64 },
    StalePosition { run: i64, expected: usize, position: usize },
    Required(String),
    Approval { run: i64, position: usize },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyHistory => {
                f.write_str("No workflow runs yet. Start a workflow in this project.")
            }
            Self::MissingRun { run, latest } => {
                write!(f, "Run #{run} was not found in this project. ")?;
                match latest {
                    Some(id) => write!(f, "Review the latest run (#{id}) before continuing."),
                    None => f.write_str("This project has no runs yet."),
                }
            }
            Self::RunComplete { .. } => f.write_str("run is already complete"),
            Self::StalePosition { expected, position, .. } => {
                write!(f, "expected position {expected}, got {position}. Refresh workflow_status")
            }
            Self::AlreadyActive { .. } => {
                f.write_str("already active. Read workflow_status before continuing")
            }
            Self::Required(task) => write!(f, "{task} is required for this workflow"),
            Self::Approval { run, position } => write!(
                f,
                "only a person can approve in the UI or with stopslop workflow approve {run} {position}"
            ),
        }
    }
}

impl std::error::Error for Refusal {}

impl Classify for Refusal {
    fn kind(&self) -> Kind {
        match self {
            Self::EmptyHistory | Self::MissingRun { .. } => Kind::NotFound,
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
        if let Some(run) = self.run() {
            details.metadata.insert("run".into(), run.to_string());
        }
        match self {
            Self::MissingRun { latest: Some(id), .. } => {
                details.metadata.insert("latest".into(), id.to_string());
            }
            Self::StalePosition { expected, .. } => {
                details.metadata.insert("expected".into(), expected.to_string());
            }
            _ => {}
        }
        details
    }
}

impl Refusal {
    fn run(&self) -> Option<i64> {
        match self {
            Self::MissingRun { run, .. }
            | Self::AlreadyActive { run }
            | Self::RunComplete { run }
            | Self::StalePosition { run, .. } => Some(*run),
            Self::EmptyHistory | Self::Required(_) | Self::Approval { .. } => None,
        }
    }
}
