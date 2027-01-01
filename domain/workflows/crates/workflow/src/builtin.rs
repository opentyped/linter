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

pub(super) const DISCOVERY: &str = "discovery";
pub(super) const PACKAGES: &str = "packages";
pub(super) const ANNOTATIONS: &str = "change/annotations";
pub(super) const GOAL_DRAFT: &str = "design/goal";
pub(super) const INVENTORY: &str = "describe/inventory";
pub(super) const CONSOLIDATE: &str = "evaluate/consolidation";
pub(super) const REQUIREMENTS: &str = "describe/requirements";
pub(super) const ASSESSMENT: &str = "assessment";
pub(super) const GENERALITY: &str = "evaluate/generality";
pub(super) const EXTRACTION: &str = "design/extraction";
pub(super) const POLICY_OUTPUT: &str = "specification";
pub(super) const GOAL_FILE: &str = ".stopslop/documents/goal.md";

/// References in tasks copied from earlier releases. Only the current IDs are bundled.
pub(super) const RENAMED_SKILLS: [(&str, &str); 4] = [
    ("process/guidance", "preload/subagent"),
    ("purpose/business", "purpose/goal"),
    ("process/refactoring", "process/testing"),
    ("structure/removal", "structure/extension"),
];
