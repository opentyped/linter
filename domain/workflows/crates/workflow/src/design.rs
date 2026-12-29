//! Order the decisions that must be settled before opening source or changing it.
use crate::setup::{APPLY, APPROVAL, GOAL, INDEPENDENT, INTERVIEW, NEW, REPORT, is_setup};
use anyhow::{Result, ensure};
use error::Error;

pub(super) const UI: &str = "ui";
pub(super) const USABILITY: &str = "evaluate/usability";
pub(super) const SCREENS: &str = "describe/screens";
pub(super) const DISCOVERY: &str = "discovery";
pub(super) const PROBLEMS: &str = "evaluate/problems";
pub(super) const EVIDENCE: &str = "evaluate/evidence";
pub(super) const PACKAGES: &str = "packages";
pub(super) const ANNOTATIONS: &str = "change/annotations";
pub(super) const SCOPE: &str = "scope";
pub(super) const GOAL_DRAFT: &str = "design/goal";
pub(super) const PRIORITIES: &str = "design/priorities";
pub(super) const INVENTORY: &str = "describe/inventory";
pub(super) const INSTRUCTIONS: &str = "change/instructions";
pub(super) const CONSOLIDATE: &str = "evaluate/consolidation";
pub(super) const REQUIREMENTS: &str = "describe/requirements";
pub(super) const DOMAINS: &str = "design/domains";
pub(super) const CONCEPTS: &str = "design/concepts";
pub(super) const ARCHITECTURE: &str = "design/architecture";
pub(super) const ALTERNATIVES: &str = "evaluate/alternatives";
pub(super) const OUTLINE: &str = "evaluate/outline";
pub(super) const ASSESSMENT: &str = "assessment";
pub(super) const IMPLEMENTATION: &str = "change/implementation";
pub(super) const BEHAVIOR: &str = "evaluate/behavior";
pub(super) const INTERFACES: &str = "evaluate/interfaces";

const BEFORE_SOURCE: [&str; 10] = [
    REQUIREMENTS,
    INDEPENDENT,
    DOMAINS,
    CONCEPTS,
    "design/responsibilities",
    ARCHITECTURE,
    ALTERNATIVES,
    "design/solution",
    "design/interfaces",
    OUTLINE,
];
const ASSESS: [&str; 2] = ["evaluate/architecture", "evaluate/concepts"];
// Only the approved product brief and instructions may change during this review.
const SCOPE_STEPS: [&str; 9] = [
    INTERVIEW,
    INVENTORY,
    "evaluate/necessity",
    PRIORITIES,
    GOAL_DRAFT,
    APPROVAL,
    GOAL,
    INSTRUCTIONS,
    REPORT,
];
const PACKAGE_STEPS: [&str; 5] =
    [INVENTORY, "evaluate/generality", ANNOTATIONS, "design/extraction", REPORT];
const DISCOVERY_STEPS: [&str; 7] =
    [INTERVIEW, INVENTORY, "describe/dependencies", PROBLEMS, EVIDENCE, ANNOTATIONS, REPORT];
const UI_STEPS: [&str; 7] = [
    SCREENS,
    USABILITY,
    "design/navigation",
    "design/components",
    IMPLEMENTATION,
    USABILITY,
    REPORT,
];
const VERIFY: [&str; 3] = [BEHAVIOR, INTERFACES, "evaluate/boundaries"];

pub(super) fn annotates(name: &str) -> bool {
    matches!(name, PACKAGES | DISCOVERY)
}

pub(super) fn required(flow: &str, id: &str) -> bool {
    BEFORE_SOURCE.contains(&id)
        || ASSESS.contains(&id)
        || VERIFY.contains(&id)
        || (flow == UI && UI_STEPS.contains(&id))
        || (flow == DISCOVERY && DISCOVERY_STEPS.contains(&id))
        || (flow == PACKAGES && PACKAGE_STEPS.contains(&id))
        || (flow == SCOPE && SCOPE_STEPS.contains(&id))
        || matches!(id, "describe/scope" | "evaluate/necessity" | REPORT | CONSOLIDATE)
}

pub(super) fn sequential(id: &str) -> bool {
    BEFORE_SOURCE.contains(&id)
        || id.starts_with("change/")
        || matches!(id, REPORT | INTERVIEW | INVENTORY | PRIORITIES | GOAL_DRAFT | EVIDENCE)
}

fn implements(id: &str) -> bool {
    matches!(id, IMPLEMENTATION | "change/integration" | "change/removal")
}

/// Apply to new runs and edits only. Old definitions remain readable for repair.
pub(super) fn validate(name: &str, tasks: &[&str]) -> Result<()> {
    let code = tasks.iter().copied().any(implements);
    if code
        || is_setup(name)
        || matches!(name, "design" | "refactor" | PACKAGES | SCOPE | DISCOVERY | UI)
    {
        require_design(name, tasks)?;
        if name != NEW {
            let inspection = tasks.iter().copied().take_while(|task| !task.starts_with("change/"));
            require_order(inspection, ASSESS)?;
        }
    }
    if code {
        let after_edits = tasks.rsplit(|id| id.starts_with("change/")).next().unwrap_or_default();
        require_order(after_edits.iter().copied(), VERIFY)?;
    }
    Ok(())
}

// Constrain the review's outputs while allowing extra read-only checks.
fn require_outputs(name: &str, tasks: &[&str], steps: &[&str]) -> Result<()> {
    let actual = tasks
        .iter()
        .copied()
        .filter(|id| steps.contains(id) || id.starts_with("change/") || *id == APPROVAL);
    ensure!(
        actual.eq(steps.iter().copied()),
        Error::invalid_argument(format!(
            "{name} requires these tasks in order and no other edits: {}",
            steps.join(", ")
        ))
        .at("steps")
    );
    Ok(())
}

fn require_milestones(name: &str, tasks: &[&str]) -> Result<()> {
    match name {
        UI => {
            require_order(tasks.iter().copied(), UI_STEPS)?;
            let baseline = tasks.iter().copied().take_while(|task| !task.starts_with("change/"));
            require_order(baseline, UI_STEPS.into_iter().take(4))
        }
        SCOPE => require_outputs(name, tasks, &SCOPE_STEPS),
        DISCOVERY => require_outputs(name, tasks, &DISCOVERY_STEPS),
        PACKAGES => require_outputs(name, tasks, &PACKAGE_STEPS),
        _ if is_setup(name) => {
            let mut remaining = tasks.iter().copied();
            require_order(&mut remaining, [GOAL_DRAFT, APPROVAL])?;
            ensure!(
                !remaining.clone().any(|id| id == GOAL_DRAFT),
                Error::invalid_argument(format!("the final {GOAL_DRAFT} must precede {APPROVAL}"))
                    .at("steps")
            );
            require_order(remaining, [GOAL, APPLY])
        }
        _ => Ok(()),
    }
}

fn require_design(name: &str, tasks: &[&str]) -> Result<()> {
    require_milestones(name, tasks)?;
    let offset = usize::from(tasks.first() == Some(&INTERVIEW));
    for (index, required) in BEFORE_SOURCE.iter().enumerate() {
        let position = offset + index;
        ensure!(
            tasks.get(position) == Some(required),
            Error::invalid_argument(format!(
                "{name} must include {required} at position {} before source inspection. Refresh bundled workflows or repair the order.",
                position + 1
            )).field("steps", "start with the requirements and independent design sequence")
        );
    }
    Ok(())
}

pub(super) fn require_review<'a>(
    ids: impl DoubleEndedIterator<Item = &'a str> + Clone,
) -> Result<()> {
    ensure!(
        ids.clone().next_back() == Some(REPORT) && !ids.clone().any(|id| id.starts_with("change/")),
        Error::invalid_argument(
            "refactor needs a read-only assessment ending with evaluate/report"
        )
        .at("steps")
    );
    require_order(ids, ASSESS)
}

fn require_order<'a>(
    mut tasks: impl Iterator<Item = &'a str>,
    required: impl IntoIterator<Item = &'static str>,
) -> Result<()> {
    for id in required {
        ensure!(
            tasks.any(|task| task == id),
            Error::invalid_argument(format!("missing or misplaced design review {id}")).field(
                "steps",
                "assess existing owners before edits and verify boundaries after edits"
            )
        );
    }
    Ok(())
}
