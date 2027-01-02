//! Guide a project without an active architecture policy.
pub(super) const INIT: &str = "No .stopslop project directory. Run `stopslop init`.";

/// Next action for a project without an architecture specification.
#[derive(Clone, Copy)]
pub enum Setup {
    /// Create local storage.
    Init,
    /// Choose a setup workflow.
    Start,
    /// Continue an unfinished setup.
    Resume {
        /// Project-local run number.
        run: i64,
    },
}

impl Setup {
    pub(super) fn workflows() -> anyhow::Result<[&'static str; 2]> {
        use crate::{Catalog, Kind};
        let catalog = Catalog::builtin()?;
        let mut candidates = catalog.workflows.iter().filter(|flow| {
            flow.produces(&catalog.tasks, "setup", Kind::Patch)
                && flow.produces(&catalog.tasks, crate::task::POLICY_OUTPUT, Kind::Patch)
                && flow.produces(&catalog.tasks, "goal", Kind::Document)
        });
        let (Some(a), Some(b), None) = (candidates.next(), candidates.next(), candidates.next())
        else {
            anyhow::bail!("expected an empty-project setup and an existing-project setup")
        };
        // Only adoption inventories existing programs.
        let existing =
            |flow: &crate::Workflow| flow.produces(&catalog.tasks, "programs", Kind::Text);
        match (existing(a), existing(b)) {
            (false, true) => Ok([&a.id, &b.id]),
            (true, false) => Ok([&b.id, &a.id]),
            _ => anyhow::bail!("ambiguous setup workflows"),
        }
    }

    /// The release's setup commands for a new checkout and an existing project.
    ///
    /// # Errors
    /// The release lacks a setup workflow for either kind of checkout.
    pub fn commands() -> anyhow::Result<[String; 2]> {
        Ok(Self::workflows()?.map(|name| format!("stopslop workflow start {name}")))
    }

    pub(super) fn explain(self, mut missing: error::Error) -> error::Error {
        if let Self::Resume { run: id } = self {
            missing = missing.with("run", id.to_string());
        }
        missing.message = format!("{} {}", missing.message, self.instruction());
        missing
    }

    fn instruction(self) -> String {
        match self {
            Self::Init => INIT.into(),
            Self::Start => match Self::commands() {
                Ok([new, existing]) => format!(
                    "Run `{existing}` for existing code or `{new}` for an empty project (MCP `workflow_start`)."
                ),
                Err(e) => e.to_string(),
            },
            Self::Resume { run: id } => format!(
                "Resume setup with `stopslop workflow status {id}` (MCP `workflow_status`, run {id})."
            ),
        }
    }
}
