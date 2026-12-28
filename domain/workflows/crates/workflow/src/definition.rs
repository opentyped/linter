//! Editable definitions. A definition may only refer to entries in the layer below it.
use crate::setup::{APPLY, APPROVAL, INDEPENDENT, INTERVIEW, PROPOSAL, is_setup};
use ::error::Error;
use anyhow::{Result, ensure};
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
    /// Applicability condition.
    pub when: String,
    /// Instructions to carry out.
    pub goal: String,
    /// Evidence required to finish.
    pub done: String,
    /// Three Markdown bullets in order, one per line. Start each with `- **Input** `,
    /// `- **Action** ` or `- **Result** ` and fill in the rest of the line.
    #[serde(default)]
    #[schemars(!default, length(min = 1))]
    #[schema(required)]
    pub example: String,
    /// Ordered skill IDs.
    pub skills: Vec<String>,
    /// Requires a separate agent.
    pub delegate: bool,
}

/// A named group of sequential assignments.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Stage name.
    pub name: String,
    /// Ordered task IDs. Repetition creates a new occurrence.
    pub tasks: Vec<String>,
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

impl Task {
    // Check writes separately so older catalogs and frozen runs remain readable.
    pub(crate) fn require_example(&self) -> Result<()> {
        let mut lines = self.example.lines().map(str::trim_end).filter(|line| !line.is_empty());
        let complete =
            ["- **Input** ", "- **Action** ", "- **Result** "].into_iter().all(|prefix| {
                lines.next().is_some_and(|line| {
                    // A tab or four spaces open a Markdown code block.
                    let bullet = line.trim_start_matches(' ');
                    line.len() - bullet.len() <= 3 && bullet.starts_with(prefix)
                })
            });
        ensure!(
            complete && lines.next().is_none(),
            Error::invalid_argument(format!("{} needs a worked example", self.id))
                .field("example", "use three unindented Markdown lines beginning with - **Input**, - **Action**, - **Result** in order")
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
            ensure!(
                !step.tasks.is_empty(),
                Error::invalid_argument(format!("{} needs nonempty stages", self.id))
                    .field("steps.tasks", "must not be empty")
            );
            for id in &step.tasks {
                identifier("steps.tasks", id, 2)?;
                ensure!(
                    tasks.contains(id.as_str()),
                    Error::failed_precondition(format!("task {id} required by {}", self.id))
                );
            }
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
