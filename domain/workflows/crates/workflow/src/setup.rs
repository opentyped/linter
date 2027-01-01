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
        use crate::embedded::SetupKind;
        let rules = crate::catalog::execution()?;
        Ok([rules.setup(SetupKind::Empty)?, rules.setup(SetupKind::Existing)?])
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
