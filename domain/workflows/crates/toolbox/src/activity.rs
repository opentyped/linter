//! Record completed project operations. Only registered names, typed outcomes and workflow IDs
//! cross this boundary. A busy or read-only log must never change a command's result.
use error::Result;
use std::{path::Path, time::Instant};
use store::logs::{
    self,
    ActivityField::{AssignmentId, Position, RunId},
};
use workflow::Question;

/// Install process-wide project tracing. Retain the guard through shutdown.
pub fn init() -> logs::Guard {
    logs::init(workflow::root)
}

/// Which client initiated the operation.
#[derive(Clone, Copy)]
pub enum Origin {
    /// A terminal command, including the editor extension.
    Cli,
    /// An agent tool invocation.
    Mcp,
    /// A user action in the local web UI.
    Ui,
}

impl Origin {
    const fn label(self) -> &'static str {
        match self {
            Self::Cli => "cli",
            Self::Mcp => "mcp",
            Self::Ui => "ui",
        }
    }
}

/// Optional links to the workflow being acted on.
#[derive(Clone, Copy, Default)]
pub struct Target {
    /// Run number.
    pub run: Option<i64>,
    /// Assignment number, independent of checklist position.
    pub assignment: Option<i64>,
    /// One-based checklist position.
    pub position: Option<i64>,
}

impl Target {
    /// Record typed request IDs even when the operation fails before returning a run.
    pub(super) fn question(&mut self, question: &Question) {
        let assignment = match question {
            Question::WorkflowStart(_) | Question::WorkflowOutput(_) => None,
            Question::WorkflowStatus { run } => {
                self.run = *run;
                None
            }
            Question::WorkflowBrief { assignment, .. }
            | Question::WorkflowInputs { assignment, .. } => Some(assignment),
            Question::WorkflowClaim(claim) => Some(&claim.assignment),
            Question::WorkflowSubmit(submit) => {
                self.position = i64::try_from(submit.position).ok();
                Some(&submit.assignment)
            }
            Question::WorkflowConsolidate(command) => Some(&command.assignment),
            Question::WorkflowDiff(changes) => {
                self.run = Some(changes.run);
                changes.assignment.as_ref()
            }
        };
        self.assignment = assignment.and_then(|id| id.parse().ok());
    }

    /// Extract positive workflow identifiers only, never a document id or the surrounding payload.
    pub fn link(&mut self, value: &serde_json::Value) {
        let id = |key: &str| {
            let item = value.get(key)?;
            item.as_i64().or_else(|| item.as_str()?.parse().ok()).filter(|n| *n > 0)
        };
        self.run = id(RunId.as_ref())
            .or_else(|| id("run"))
            .or_else(|| id(store::WORKFLOW_ID))
            .or(self.run);
        self.assignment =
            id(AssignmentId.as_ref()).or_else(|| id(Question::ASSIGNMENT)).or(self.assignment);
        self.position = id(Position.as_ref()).or(self.position);
    }
}

/// Records the public outcome of an operation under its initiating client.
#[derive(Clone, Copy)]
pub struct Journal {
    origin: Origin,
}

impl Journal {
    /// Open lazily so schema discovery requires no thread or database.
    #[must_use]
    pub const fn new(origin: Origin) -> Self {
        Self { origin }
    }

    /// Time one operation. Use a known name, never a request path or user input.
    ///
    /// # Errors
    /// Exactly the operation's own failure.
    pub fn record<T>(
        &self,
        directory: &Path,
        name: &str,
        action: impl FnOnce(&mut Target) -> Result<T>,
    ) -> Result<T> {
        let span = tracing::info_span!(
            target: "activity", parent: None, "operation",
            origin = self.origin.label(), operation = name,
            run_id = tracing::field::Empty, assignment_id = tracing::field::Empty,
            position = tracing::field::Empty,
        );
        logs::project(&span, directory);
        let _entered = span.enter();
        let start = Instant::now();
        let mut link = Target::default();
        let result = action(&mut link);
        // Setup guidance must leave an unfinished project unchanged.
        // A failed upgrade may have stopped at an unrelated destination database.
        if result.as_ref().is_err_and(|e| {
            e.reason.as_deref() == Some(command::MISSING_SPEC)
                || (matches!(self.origin, Origin::Cli) && name == "upgrade")
        }) {
            return result;
        }
        let duration_ms = i64::try_from(start.elapsed().as_millis()).unwrap_or(i64::MAX);
        span.record(RunId.as_ref(), link.run.filter(|n| *n > 0));
        span.record(AssignmentId.as_ref(), link.assignment.filter(|n| *n > 0));
        span.record(Position.as_ref(), link.position.filter(|n| *n > 0));
        match &result {
            Ok(_) => tracing::info!(target: "activity", duration_ms, message = "Completed"),
            Err(error) => tracing::error!(
                target: "activity", duration_ms, error_kind = error.kind.as_str(), message = "Failed"
            ),
        }
        result
    }
}
