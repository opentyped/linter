//! Order the decisions that must be settled before opening source or changing it.
use crate::builtin::{
    ANNOTATIONS, APPLY, APPROVAL, DISCOVERY, EXTRACTION, GENERALITY, GOAL, GOAL_DRAFT, INTERVIEW,
    INVENTORY, NEW, PACKAGES, REPORT, is_setup,
};
use crate::{Context, Stage, Task};
use anyhow::{Result, bail, ensure};
use error::Error;

pub(super) const REFACTOR: &str = "refactor";
pub(super) const UI: &str = "ui";
pub(super) const USABILITY: &str = "evaluate/usability";
pub(super) const SCREENS: &str = "describe/screens";
pub(super) const PROBLEMS: &str = "evaluate/problems";
pub(super) const EVIDENCE: &str = "evaluate/evidence";
pub(super) const SCOPE: &str = "scope";
pub(super) const PRIORITIES: &str = "design/priorities";
pub(super) const INSTRUCTIONS: &str = "change/instructions";
pub(super) const DOMAINS: &str = "design/domains";
pub(super) const CONCEPTS: &str = "design/concepts";
pub(super) const ARCHITECTURE: &str = "design/architecture";
pub(super) const ALTERNATIVES: &str = "evaluate/alternatives";
pub(super) const OUTLINE: &str = "evaluate/outline";
pub(super) const IMPLEMENTATION: &str = "change/implementation";
pub(super) const BEHAVIOR: &str = "evaluate/behavior";
pub(super) const INTERFACES: &str = "evaluate/interfaces";

const PRIMARY: [&str; 4] = [DOMAINS, CONCEPTS, "design/responsibilities", ARCHITECTURE];
const CONTRACTS: [&str; 4] = [ALTERNATIVES, "design/solution", "design/interfaces", OUTLINE];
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
const PACKAGE_STEPS: [&str; 5] = [INVENTORY, GENERALITY, ANNOTATIONS, EXTRACTION, REPORT];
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

const CODE_CHANGES: [&str; 3] = [IMPLEMENTATION, "change/integration", "change/removal"];

/// Milestones govern task order and what can run in parallel.
struct Design<'a> {
    name: &'a str,
    steps: &'static [&'static str],
    changes_code: bool,
}

impl<'a> Design<'a> {
    fn required(name: &'a str, tasks: &[&str]) -> Option<Self> {
        let changes_code = tasks.iter().any(|id| CODE_CHANGES.contains(id));
        let steps: &[&str] = match name {
            SCOPE => &SCOPE_STEPS,
            DISCOVERY => &DISCOVERY_STEPS,
            PACKAGES => &PACKAGE_STEPS,
            UI => &UI_STEPS,
            _ if changes_code || is_setup(name) || matches!(name, "design" | REFACTOR) => &[],
            _ => return None,
        };
        Some(Self { name, steps, changes_code })
    }

    fn require_milestones(&self, tasks: &[&str]) -> Result<()> {
        match self.name {
            UI => {
                let steps = self.steps.iter().copied();
                require_order(tasks.iter().copied(), steps.clone())?;
                let baseline =
                    tasks.iter().copied().take_while(|task| !task.starts_with("change/"));
                require_order(baseline, steps.take_while(|&id| id != IMPLEMENTATION))
            }
            name if is_setup(name) => require_setup(tasks),
            _ if self.steps.is_empty() => Ok(()),
            _ => self.require_outputs(tasks),
        }
    }

    // Constrain the review's outputs while allowing extra read-only checks.
    fn require_outputs(&self, tasks: &[&str]) -> Result<()> {
        let actual = tasks
            .iter()
            .copied()
            .filter(|&id| self.steps.contains(&id) || id.starts_with("change/") || id == APPROVAL);
        ensure!(
            actual.eq(self.steps.iter().copied()),
            Error::invalid_argument(format!(
                "{} requires these tasks in order and no other edits: {}",
                self.name,
                self.steps.join(", ")
            ))
            .at("stages")
        );
        Ok(())
    }

    fn require_reviews(&self, stages: &[Stage], catalog: &[Task]) -> Result<()> {
        let no_edits = |stage: &&Stage| !stage.writes(catalog);
        if self.name != NEW {
            require_all(stages.iter().take_while(no_edits), &ASSESS)?;
        }
        if self.changes_code {
            require_all(stages.iter().rev().take_while(no_edits), &VERIFY)?;
        }
        Ok(())
    }
}

/// Protect the sequence of independent design, inspection and verification.
pub(super) fn validate(name: &str, stages: &[Stage], catalog: &[Task]) -> Result<()> {
    let tasks: Vec<_> = stages.iter().flat_map(Stage::tasks).collect();
    let Some(design) = Design::required(name, &tasks) else { return Ok(()) };
    require_design(stages)?;
    design.require_milestones(&tasks)?;
    design.require_reviews(stages, catalog)?;
    if !design.steps.is_empty() {
        stages.iter().try_for_each(|stage| stage.validate_handoff(name, design.steps))?;
    }
    Ok(())
}

fn require_all<'a>(stages: impl Iterator<Item = &'a Stage>, required: &[&str]) -> Result<()> {
    let tasks: Vec<_> = stages.flat_map(Stage::tasks).collect();
    for id in required {
        ensure!(
            tasks.contains(id),
            Error::invalid_argument(format!("missing or misplaced review {id}")).field(
                "stages",
                "finish assessment before edits and verify the combined result in a later stage"
            )
        );
    }
    Ok(())
}

fn require_setup(tasks: &[&str]) -> Result<()> {
    let mut remaining = tasks.iter().copied();
    require_order(&mut remaining, [GOAL_DRAFT, APPROVAL])?;
    ensure!(
        !remaining.clone().any(|id| id == GOAL_DRAFT),
        Error::invalid_argument(format!("the final {GOAL_DRAFT} must precede {APPROVAL}"))
            .at("stages")
    );
    require_order(remaining, [GOAL, APPLY])
}

fn require_design(stages: &[Stage]) -> Result<()> {
    const BRIEF: &str = "publish describe/requirements.brief before starting the blind groups";
    const BLIND: &str =
        "give independent design and the primary domain and concept design to two blind groups";
    let mut stages = stages.iter().peekable();
    stages.next_if(|s| s.tasks().eq([INTERVIEW]));
    ensure!(
        stages.next().is_some_and(Stage::publishes_brief),
        Error::invalid_argument(BRIEF).at("stages")
    );
    ensure!(
        stages.next().is_some_and(|s| s.blind_pair(&PRIMARY)),
        Error::invalid_argument(BLIND).at("stages")
    );
    require_contracts(stages)
}

fn require_contracts<'a>(mut stages: impl Iterator<Item = &'a Stage>) -> Result<()> {
    let mut required = CONTRACTS.into_iter().peekable();
    while let Some(&next) = required.peek() {
        let valid = stages.next().is_some_and(|stage| {
            matches!(stage.groups.as_slice(), [group] if group.context == Context::Report)
                && stage.tasks().all(|id| required.next() == Some(id))
        });
        if !valid {
            let message = format!("finish {next} in a report group before inspecting source");
            bail!(Error::invalid_argument(message).at("stages"));
        }
    }
    Ok(())
}

pub(super) fn require_review(stages: &[Stage], catalog: &[Task]) -> Result<()> {
    ensure!(
        stages.last().is_some_and(|stage| stage.tasks().last() == Some(REPORT))
            && !stages.iter().any(|s| s.writes(catalog)),
        Error::invalid_argument(
            "refactor needs a read-only assessment ending with evaluate/report"
        )
        .at("stages")
    );
    require_all(stages.iter(), &ASSESS)
}

fn require_order<'a>(
    mut tasks: impl Iterator<Item = &'a str>,
    required: impl IntoIterator<Item = &'static str>,
) -> Result<()> {
    for id in required {
        ensure!(
            tasks.any(|task| task == id),
            Error::invalid_argument(format!("missing or misplaced design review {id}")).field(
                "stages",
                "assess existing owners before edits and verify boundaries after edits"
            )
        );
    }
    Ok(())
}
