//! Reserved IDs with execution semantics beyond the instructions in the catalog.
pub(crate) const INTERVIEW: &str = "design/interview";
pub(crate) const PROPOSAL: &str = "design/specification";
pub(crate) const APPROVAL: &str = "design/approval";
pub(crate) const GOAL: &str = "change/goal";
pub(crate) const APPLY: &str = "change/specification";
pub(crate) const INDEPENDENT: &str = "design/independent";
pub(crate) const REPORT: &str = "evaluate/report";

pub(crate) fn is_setup(name: &str) -> bool {
    matches!(name, "start_new" | "start_existing")
}
