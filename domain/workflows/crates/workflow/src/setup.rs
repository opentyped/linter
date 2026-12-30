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
            Self::Start => "Run `stopslop workflow start start_existing` for existing code or \
                `stopslop workflow start start_new` for an empty project (MCP `workflow_start`)."
                .into(),
            Self::Resume { run: id } => format!(
                "Resume setup with `stopslop workflow status {id}` (MCP `workflow_status`, run {id})."
            ),
        }
    }
}
