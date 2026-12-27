//! Editable definitions. A definition may only refer to entries in the layer below it.
use crate::setup::{APPLY, APPROVAL, INDEPENDENT, INTERVIEW, PROPOSAL, is_setup};
use ::error::Error;
use anyhow::{Context as _, Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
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

/// The editable part of the catalog.
#[derive(Default, Serialize, Deserialize)]
pub struct Catalog {
    /// Grouped by ID prefix.
    pub skills: Vec<Skill>,
    /// Refer to skills by ID.
    pub tasks: Vec<Task>,
    /// Refer to tasks by ID.
    pub workflows: Vec<Workflow>,
}

fn identifier(field: &str, id: &str, parts: usize) -> Result<()> {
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
pub(crate) const EXPECTED_KIND: &str = "expected skill, task or workflow";
pub(crate) const COMPLIANCE: &str = "evaluate/compliance";

impl Task {
    fn validate(&self, skills: &BTreeSet<&str>) -> Result<()> {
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
    fn validate(&self, tasks: &BTreeSet<&str>) -> Result<()> {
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

#[derive(Serialize)]
struct Summary<'a> {
    kind: &'static str,
    id: &'a str,
    description: &'a str,
}

impl Catalog {
    pub(crate) fn validate(&self) -> Result<()> {
        let skills = self.skill_ids()?;
        let tasks = self.task_ids(&skills)?;
        let mut names = BTreeSet::new();
        for flow in &self.workflows {
            ensure!(
                names.insert(&flow.id),
                Error::already_exists(format!("duplicate workflow {}", flow.id))
            );
            flow.validate(&tasks)?;
        }
        Ok(())
    }

    fn skill_ids(&self) -> Result<BTreeSet<&str>> {
        let mut skills = BTreeSet::new();
        for skill in &self.skills {
            identifier("id", &skill.id, 2)?;
            ensure!(
                !skill.body.trim().is_empty(),
                Error::invalid_argument(format!("empty skill {}", skill.id))
                    .field("body", NOT_BLANK)
            );
            ensure!(
                skills.insert(skill.id.as_str()),
                Error::already_exists(format!("duplicate skill {}", skill.id))
            );
        }
        Ok(skills)
    }

    fn task_ids(&self, skills: &BTreeSet<&str>) -> Result<BTreeSet<&str>> {
        let mut tasks = BTreeSet::new();
        for task in &self.tasks {
            task.validate(skills)?;
            ensure!(
                tasks.insert(task.id.as_str()),
                Error::already_exists(format!("duplicate task {}", task.id))
            );
        }
        Ok(tasks)
    }

    /// Read one definition or compact summaries, optionally filtered by kind.
    ///
    /// # Errors
    /// An ID requires a kind. Invalid selectors are invalid arguments. A missing
    /// definition returns `NotFound`, while a list with no matches returns `[]`.
    pub fn inspect(&self, kind: Option<&str>, id: Option<&str>) -> Result<Value> {
        ensure!(
            matches!(kind, None | Some("skill" | "task" | "workflow")),
            Error::invalid_argument("unknown catalog kind: choose skill, task or workflow")
                .field("kind", EXPECTED_KIND)
        );
        if let Some(id) = id {
            let kind = kind.with_context(|| {
                Error::invalid_argument("supply kind with id").field("kind", "required with id")
            })?;
            return self.definition(kind, id);
        }
        let entries: Vec<_> =
            self.summaries().filter(|entry| kind.is_none_or(|k| k == entry.kind)).collect();
        serde_json::to_value(entries)
            .context(Error::internal("could not serialize catalog summaries"))
    }

    fn definition(&self, kind: &str, id: &str) -> Result<Value> {
        identifier("id", id, if kind == "workflow" { 1 } else { 2 })?;
        let entry = match kind {
            "skill" => self.skills.iter().find(|s| s.id == id).map(serde_json::to_value),
            "task" => self.tasks.iter().find(|t| t.id == id).map(serde_json::to_value),
            _ => self.workflows.iter().find(|w| w.id == id).map(serde_json::to_value),
        };
        entry
            .with_context(|| Error::not_found(format!("unknown {kind} {id}")))?
            .context(Error::internal("could not serialize catalog definition"))
    }

    fn summaries(&self) -> impl Iterator<Item = Summary<'_>> {
        let skills = self.skills.iter().map(|s| Summary {
            kind: "skill",
            id: &s.id,
            description: s.body.lines().next().unwrap_or_default(),
        });
        let tasks = self.tasks.iter().map(|t| Summary {
            kind: "task",
            id: &t.id,
            description: &t.description,
        });
        let workflows = self.workflows.iter().map(|w| Summary {
            kind: "workflow",
            id: &w.id,
            description: &w.description,
        });
        skills.chain(tasks).chain(workflows)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::error::Kind;

    fn rejected<T>(result: Result<T>) -> Result<Error> {
        Ok(Error::from(result.err().context("expected catalog rejection")?))
    }

    #[test]
    fn inspection_distinguishes_empty_lists_invalid_queries_and_missing_entries() -> Result<()> {
        let catalog = Catalog::default();
        assert_eq!(catalog.inspect(Some("task"), None)?, serde_json::json!([]));
        for (kind, id) in
            [(Some("other"), None), (None, Some("design")), (Some("task"), Some("invalid"))]
        {
            assert_eq!(rejected(catalog.inspect(kind, id))?.kind, Kind::InvalidArgument);
        }
        let missing = rejected(catalog.inspect(Some("task"), Some("design/example")))?;
        assert_eq!(missing.kind, Kind::NotFound);
        assert!(missing.message.contains("design/example"));
        Ok(())
    }

    #[test]
    fn empty_body_and_duplicate_id_require_different_corrections() -> Result<()> {
        let mut catalog = Catalog::default();
        let mut skill = Skill { id: "behavior/errors".into(), body: " ".into() };
        catalog.skills.push(skill.clone());
        assert_eq!(rejected(catalog.validate())?.kind, Kind::InvalidArgument);
        skill.body = "Lesson".into();
        catalog.skills = vec![skill.clone(), skill];
        assert_eq!(rejected(catalog.validate())?.kind, Kind::AlreadyExists);
        Ok(())
    }

    #[test]
    fn missing_dependency_blocks_a_valid_workflow_until_the_task_exists() -> Result<()> {
        let workflow = Workflow {
            id: "example".into(),
            description: "Example".into(),
            steps: vec![Step { name: "review".into(), tasks: vec!["evaluate/tests".into()] }],
        };
        let missing = rejected(workflow.validate(&BTreeSet::new()))?;
        assert_eq!(missing.kind, Kind::FailedPrecondition);
        assert!(missing.message.contains("evaluate/tests"));
        workflow.validate(&BTreeSet::from(["evaluate/tests"]))
    }
}
