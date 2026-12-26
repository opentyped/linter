//! Editable definitions. A definition may only refer to entries in the layer below it.
use crate::setup::{APPLY, APPROVAL, INDEPENDENT, INTERVIEW, PROPOSAL, is_setup};
use anyhow::{Context as _, Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// One Markdown lesson. The first segment of its ID is its group.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    /// group/name
    pub id: String,
    /// Complete Markdown.
    pub body: String,
}

/// A reusable assignment with a checkable result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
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
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// Stage name.
    pub name: String,
    /// Ordered task IDs. Repetition creates a new occurrence.
    pub tasks: Vec<String>,
}

/// A sequence of stages.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    /// Short name used to start a run.
    pub id: String,
    /// When to choose this workflow.
    pub description: String,
    /// In execution order.
    pub steps: Vec<Step>,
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

fn identifier(id: &str, parts: usize) -> Result<()> {
    ensure!(
        id.len() <= 120
            && id.split('/').count() == parts
            && id.split('/').all(|part| !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_lowercase()
                    || b.is_ascii_digit()
                    || matches!(b, b'-' | b'_'))),
        "invalid id '{id}': use {} with lowercase letters, digits, '-' or '_'",
        if parts == 1 { "name" } else { "group/name" }
    );
    Ok(())
}

pub(crate) const COMPLIANCE: &str = "evaluate/compliance";

impl Task {
    fn validate(&self, skills: &BTreeSet<&str>) -> Result<()> {
        identifier(&self.id, 2)?;
        let fields = [&self.description, &self.when, &self.goal, &self.done];
        ensure!(
            fields.iter().all(|s| !s.trim().is_empty()),
            "{} needs description, when, goal and done",
            self.id
        );
        ensure!(self.id != INDEPENDENT || self.delegate, "blind design requires a fresh agent");
        let mut seen = BTreeSet::new();
        for id in &self.skills {
            ensure!(skills.contains(id.as_str()), "skill {id} required by {}", self.id);
            ensure!(seen.insert(id), "duplicate skill {id} on {}", self.id);
        }
        Ok(())
    }
}

impl Workflow {
    fn validate(&self, tasks: &BTreeSet<&str>) -> Result<()> {
        identifier(&self.id, 1)?;
        ensure!(
            !self.description.trim().is_empty() && !self.steps.is_empty(),
            "{} needs description and steps",
            self.id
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
            identifier(&step.name, 1)?;
            ensure!(stages.insert(&step.name), "duplicate stage {}", step.name);
            ensure!(!step.tasks.is_empty(), "{} needs nonempty stages", self.id);
            for id in &step.tasks {
                ensure!(tasks.contains(id.as_str()), "task {id} required by {}", self.id);
            }
        }
        Ok(())
    }

    fn validate_setup(&self) -> Result<()> {
        let ids: Vec<_> =
            self.steps.iter().flat_map(|step| &step.tasks).map(String::as_str).collect();
        ensure!(ids.first() == Some(&INTERVIEW), "setup must start with {INTERVIEW}");
        let required = [INTERVIEW, PROPOSAL, APPROVAL, APPLY];
        let milestones = ids.iter().copied().filter(|id| required.contains(id));
        ensure!(
            milestones.eq(required),
            "setup requires exactly one of each in order: {}",
            required.join(", ")
        );
        let mut before = ids.iter().take_while(|&&id| id != APPROVAL);
        ensure!(!before.any(|id| id.starts_with("change/")), "no changes before {APPROVAL}");
        let mut after = ids.iter().skip_while(|&&id| id != APPLY);
        ensure!(after.any(|&id| id == COMPLIANCE), "setup requires {COMPLIANCE} after {APPLY}");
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
            ensure!(names.insert(&flow.id), "duplicate workflow {}", flow.id);
            flow.validate(&tasks)?;
        }
        Ok(())
    }

    fn skill_ids(&self) -> Result<BTreeSet<&str>> {
        let mut skills = BTreeSet::new();
        for skill in &self.skills {
            identifier(&skill.id, 2)?;
            ensure!(
                !skill.body.trim().is_empty() && skills.insert(skill.id.as_str()),
                "empty or duplicate skill {}",
                skill.id
            );
        }
        Ok(skills)
    }

    fn task_ids(&self, skills: &BTreeSet<&str>) -> Result<BTreeSet<&str>> {
        let mut tasks = BTreeSet::new();
        for task in &self.tasks {
            task.validate(skills)?;
            ensure!(tasks.insert(task.id.as_str()), "duplicate task {}", task.id);
        }
        Ok(tasks)
    }

    /// Read one definition or compact summaries, optionally filtered by kind.
    ///
    /// # Errors
    /// On an invalid kind or missing ID.
    pub fn inspect(&self, kind: Option<&str>, id: Option<&str>) -> Result<Value> {
        ensure!(
            matches!(kind, None | Some("skill" | "task" | "workflow")),
            "unknown catalog kind: choose skill, task or workflow"
        );
        if let Some(id) = id {
            return self.definition(kind.context("supply kind with id")?, id);
        }
        let entries: Vec<_> =
            self.summaries().filter(|entry| kind.is_none_or(|k| k == entry.kind)).collect();
        Ok(serde_json::to_value(entries)?)
    }

    fn definition(&self, kind: &str, id: &str) -> Result<Value> {
        let entry = match kind {
            "skill" => self.skills.iter().find(|s| s.id == id).map(serde_json::to_value),
            "task" => self.tasks.iter().find(|t| t.id == id).map(serde_json::to_value),
            _ => self.workflows.iter().find(|w| w.id == id).map(serde_json::to_value),
        };
        Ok(entry.with_context(|| format!("unknown definition {id}"))??)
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
