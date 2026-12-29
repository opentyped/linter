//! Editable definitions. A definition may only refer to entries in the layer below it.
use crate::design;
use crate::setup::{APPLY, APPROVAL, INDEPENDENT, INTERVIEW, PROPOSAL, is_setup};
use ::error::Error;
use anyhow::{Context as _, Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// One Markdown lesson. The first segment of its ID is its group.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    /// group/name
    pub id: String,
    /// Complete Markdown.
    pub body: String,
}

/// A reusable assignment with a checkable result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Task {
    /// category/name
    pub id: String,
    /// One line describing the result.
    pub description: String,
    /// Markdown describing when the task applies.
    pub when: String,
    /// Markdown instructions independent of any particular tool.
    pub goal: String,
    /// Two Markdown lines. Start with `- **Deliverable** ` and `- **Check** ` in order.
    pub done: String,
    /// Three Markdown bullets in order, one per line. Start each with `- **Input** `,
    /// `- **Action** ` or `- **Result** `. Begin Input with one relative file path in
    /// backticks, a space and the concrete situation.
    #[serde(default)]
    #[schemars(!default, length(min = 1))]
    #[schema(required)]
    pub example: String,
    /// Ordered skill IDs.
    pub skills: Vec<String>,
    /// Requires a separate agent.
    pub delegate: bool,
}

/// A stage of ordered tasks or independent review assignments.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Stage name.
    pub name: String,
    /// Ordered task IDs. Repetition creates a new occurrence.
    pub tasks: Vec<String>,
    /// Allow independent delegates to report in any order. Only read-only tasks qualify.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub parallel: bool,
}

impl Step {
    fn validate(&self, flow: &str, tasks: &BTreeSet<&str>) -> Result<()> {
        ensure!(
            !self.tasks.is_empty(),
            Error::invalid_argument(format!("{flow} needs nonempty stages"))
                .field("steps.tasks", "must not be empty")
        );
        self.tasks.iter().try_for_each(|id| require_task(id, flow, tasks))
    }

    // Plans still report review evidence even when source annotations are omitted.
    pub(super) fn included(&self, flow: &str, mode: &str) -> bool {
        !(design::annotates(flow) && mode == "plan" && self.tasks == [design::ANNOTATIONS])
    }

    /// The plan stops at the first write or request for approval, including inside a stage.
    pub(super) fn scheduled(&self, mode: &str) -> &[String] {
        let stops = |id: &String| id.starts_with("change/") || id == APPROVAL;
        let end = if mode == "full" { None } else { self.tasks.iter().position(stops) };
        &self.tasks[..end.unwrap_or(self.tasks.len())]
    }
}

fn require_task(id: &str, flow: &str, tasks: &BTreeSet<&str>) -> Result<()> {
    identifier("steps.tasks", id, 2)?;
    ensure!(
        id != design::CONSOLIDATE,
        Error::invalid_argument(
            "the coordinator task is added automatically at the end of each stage"
        )
        .at("steps.tasks")
    );
    ensure!(
        tasks.contains(id),
        Error::failed_precondition(format!("task {id} required by {flow}"))
    );
    Ok(())
}

/// A sequence of stages.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    /// Short name used to start a run.
    pub id: String,
    /// When to choose this workflow.
    pub description: String,
    /// In execution order.
    pub steps: Vec<Step>,
}

/// Definitions are distinguished by their required fields.
#[derive(Deserialize, Serialize, JsonSchema, utoipa::ToSchema)]
#[serde(untagged)]
pub enum Definition {
    /// Markdown lesson.
    Skill(Skill),
    /// Task assignment.
    Task(Task),
    /// Ordered stages.
    Workflow(Workflow),
}

impl Definition {
    /// The storage key is determined by the definition itself.
    #[must_use]
    pub fn key(&self) -> (&'static str, &str) {
        match self {
            Self::Skill(item) => ("skill", &item.id),
            Self::Task(item) => ("task", &item.id),
            Self::Workflow(item) => ("workflow", &item.id),
        }
    }
}

pub(crate) fn identifier(field: &str, id: &str, parts: usize) -> Result<()> {
    ensure!(
        id.len() <= 120
            && id.split('/').count() == parts
            && id.split('/').all(|part| !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_lowercase()
                    || b.is_ascii_digit()
                    || matches!(b, b'-' | b'_'))),
        Error::invalid_argument(format!(
            "invalid id: use {} (at most 120 bytes) with lowercase letters, digits, '-' or '_'",
            if parts == 1 { "name" } else { "group/name" }
        ))
        .field(field, "invalid identifier")
    );
    Ok(())
}

pub(crate) const NOT_BLANK: &str = "must not be blank";
pub(crate) const COMPLIANCE: &str = "evaluate/compliance";

impl Skill {
    pub(crate) fn validate(&self) -> Result<()> {
        identifier("id", &self.id, 2)?;
        ensure!(
            !self.body.trim().is_empty(),
            Error::invalid_argument(format!("empty skill {}", self.id)).field("body", NOT_BLANK)
        );
        Ok(())
    }
}

// Up to three spaces indent a Markdown bullet. Four spaces or a tab start a code block.
fn bullets<'a, const N: usize>(text: &'a str, labels: [&str; N]) -> Option<[&'a str; N]> {
    let mut lines = text.lines().map(str::trim_end).filter(|line| !line.is_empty());
    let mut values = [""; N];
    for (value, label) in values.iter_mut().zip(labels) {
        let line = lines.next()?;
        let bullet = line.trim_start_matches(' ');
        if line.len() - bullet.len() > 3 {
            return None;
        }
        *value = bullet.strip_prefix(label)?;
    }
    lines.next().is_none().then_some(values)
}

fn example_file(input: &str) -> bool {
    let Some((file, _)) = input.strip_prefix('`').and_then(|s| s.split_once("` ")) else {
        return false;
    };
    !file.starts_with("~/")
        && file.split('/').all(|part| !matches!(part, "" | "." | ".."))
        && !file.contains("...")
        && !file.contains(|c: char| {
            c.is_whitespace() || c.is_control() || "\\:*?#[]{},<>|…`".contains(c)
        })
}

impl Task {
    // Check writes separately so older catalogs and frozen runs remain readable.
    pub(crate) fn require_evidence(&self) -> Result<()> {
        ensure!(
            self.id != design::CONSOLIDATE || !self.delegate,
            Error::invalid_argument("the coordinator must consolidate each stage").at("delegate")
        );
        ensure!(
            self.id != design::CONCEPTS || self.delegate,
            Error::invalid_argument("the primary concept model requires a fresh agent")
                .field("delegate", "required for independent concepts")
        );
        ensure!(
            bullets(&self.done, ["- **Deliverable** ", "- **Check** "]).is_some(),
            Error::invalid_argument(format!("{} needs a deliverable and a check", self.id)).field(
                "done",
                "write - **Deliverable** and - **Check** on separate Markdown lines"
            )
        );
        let example = bullets(&self.example, ["- **Input** ", "- **Action** ", "- **Result** "]);
        ensure!(
            example.is_some_and(|[input, _, _]| example_file(input)),
            Error::invalid_argument(format!("{} needs a worked example", self.id))
                .field("example", "write - **Input**, - **Action**, - **Result** on separate Markdown lines. Begin Input with a relative file in backticks and describe the case")
        );
        Ok(())
    }

    pub(crate) fn validate(&self, skills: &BTreeSet<&str>) -> Result<()> {
        identifier("id", &self.id, 2)?;
        let fields = [&self.description, &self.when, &self.goal, &self.done];
        ensure!(
            fields.iter().all(|s| !s.trim().is_empty()),
            Error::invalid_argument(format!("{} needs description, when, goal and done", self.id))
        );
        ensure!(
            self.id != INDEPENDENT || self.delegate,
            Error::invalid_argument("blind design requires a fresh agent")
                .field("delegate", "required for blind design")
        );
        let mut seen = BTreeSet::new();
        for id in &self.skills {
            identifier("skills", id, 2)?;
            ensure!(
                skills.contains(id.as_str()),
                Error::failed_precondition(format!("skill {id} required by {}", self.id))
            );
            ensure!(
                seen.insert(id),
                Error::invalid_argument(format!("duplicate skill {id} on {}", self.id))
                    .field("skills", "duplicate skill")
            );
        }
        Ok(())
    }
}

impl Workflow {
    pub(super) fn validate_design(&self) -> Result<()> {
        let tasks = self.steps.iter().flat_map(|s| s.tasks.iter().map(String::as_str));
        design::validate(&self.id, &tasks.collect::<Vec<_>>())?;
        if design::annotates(&self.id) {
            ensure!(
                self.steps.iter().any(|s| s.tasks == [design::ANNOTATIONS]),
                Error::invalid_argument("put change/annotations in its own stage").at("steps")
            );
        }
        if self.id == "refactor" {
            let stages = self.review_stages()?;
            let review = stages.iter().flat_map(|s| s.tasks.iter().map(String::as_str));
            design::require_review(review)?;
        }
        Ok(())
    }

    pub(super) fn review_stages(&self) -> Result<&[Step]> {
        let end = self
            .steps
            .iter()
            .position(|s| s.name == design::ASSESSMENT)
            .context(Error::failed_precondition("review needs an assessment stage"))?;
        Ok(&self.steps[..=end])
    }

    pub(crate) fn validate(&self, tasks: &BTreeSet<&str>) -> Result<()> {
        identifier("id", &self.id, 1)?;
        ensure!(
            !self.description.trim().is_empty() && !self.steps.is_empty(),
            Error::invalid_argument(format!("{} needs description and steps", self.id))
        );
        self.validate_stages(tasks)?;
        if is_setup(&self.id) {
            self.validate_setup()?;
        }
        Ok(())
    }

    fn validate_stages(&self, tasks: &BTreeSet<&str>) -> Result<()> {
        let mut stages = BTreeSet::new();
        for step in &self.steps {
            identifier("steps.name", &step.name, 1)?;
            ensure!(
                stages.insert(&step.name),
                Error::invalid_argument(format!("duplicate stage {}", step.name))
                    .field("steps.name", "duplicate stage")
            );
            step.validate(&self.id, tasks)?;
        }
        Ok(())
    }

    fn validate_setup(&self) -> Result<()> {
        let ids: Vec<_> =
            self.steps.iter().flat_map(|step| &step.tasks).map(String::as_str).collect();
        ensure!(
            ids.first() == Some(&INTERVIEW),
            Error::invalid_argument(format!("setup must start with {INTERVIEW}"))
                .field("steps", "interview must come first")
        );
        let required = [INTERVIEW, PROPOSAL, APPROVAL, APPLY];
        let milestones = ids.iter().copied().filter(|id| required.contains(id));
        ensure!(
            milestones.eq(required),
            Error::invalid_argument(format!(
                "setup requires exactly one of each in order: {}",
                required.join(", ")
            ))
            .field("steps", "invalid setup milestone sequence")
        );
        let mut before = ids.iter().take_while(|&&id| id != APPROVAL);
        ensure!(
            !before.any(|id| id.starts_with("change/")),
            Error::invalid_argument(format!("no changes before {APPROVAL}"))
                .field("steps", "changes require prior approval")
        );
        let mut after = ids.iter().skip_while(|&&id| id != APPLY);
        ensure!(
            after.any(|&id| id == COMPLIANCE),
            Error::invalid_argument(format!("setup requires {COMPLIANCE} after {APPLY}"))
                .field("steps", "missing compliance check after applying the spec")
        );
        Ok(())
    }
}
