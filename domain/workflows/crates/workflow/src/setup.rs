//! Reserved IDs with execution semantics beyond the instructions in the catalog.
pub(crate) const INTERVIEW: &str = "design/interview";
pub(crate) const PROPOSAL: &str = "design/specification";
pub(crate) const APPROVAL: &str = "design/approval";
pub(crate) const GOAL: &str = "change/goal";
pub(crate) const APPLY: &str = "change/specification";
pub(crate) const INDEPENDENT: &str = "design/independent";
pub(crate) const REPORT: &str = "evaluate/report";

pub(super) const NEW: &str = "start_new";
pub(super) const EXISTING: &str = "start_existing";
pub(super) const NAMES: [&str; 2] = [NEW, EXISTING];

pub(crate) fn is_setup(name: &str) -> bool {
    NAMES.contains(&name)
}

pub(super) const INIT: &str = "Missing local project database. Run `stopslop init`.";
pub(super) const SEED: &str = "Missing project defaults. Run `stopslop seed`.";

/// Next action for a project without an architecture specification.
#[derive(Clone, Copy)]
pub enum Setup {
    /// Create local storage.
    Init,
    /// Populate the empty catalog.
    Seed,
    /// Restore missing setup definitions.
    Restore,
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
            Self::Seed => SEED.into(),
            Self::Restore => "A setup workflow is missing. `stopslop seed` restores defaults \
                and overwrites bundled skills and tasks."
                .into(),
            Self::Start => "Run `stopslop workflow start start_existing` for existing code or \
                `stopslop workflow start start_new` for an empty project (MCP `workflow_start`)."
                .into(),
            Self::Resume { run: id } => format!(
                "Resume setup with `stopslop workflow status {id}` (MCP `workflow_status`, run {id})."
            ),
        }
    }
}
