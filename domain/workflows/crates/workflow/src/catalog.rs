//! Project definitions and their ordered assignments.
use crate::{
    Instruction, Item, Skill, StagePreview, Step, Task, Workflow,
    definition::identifier,
    design,
    instruction::{operation, scope},
    setup::{REPORT, is_setup},
    stage,
};
use ::error::Error;
use anyhow::{Context as _, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use store::ranking::{Query, Ranker, Record};

pub(crate) const EXPECTED_KIND: &str = "expected skill, task or workflow";

// Stage, task and whether this assignment may run beside its siblings.
type Assignment<'a> = (&'a str, &'a str, bool);

pub(super) fn validate_kind(kind: Option<&str>) -> Result<()> {
    ensure!(
        matches!(kind, None | Some("skill" | "task" | "workflow")),
        Error::invalid_argument("unknown catalog kind: choose skill, task or workflow")
            .field("kind", EXPECTED_KIND)
    );
    Ok(())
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

#[derive(Serialize)]
struct Summary<'a> {
    kind: &'static str,
    id: &'a str,
    description: &'a str,
}

#[derive(Serialize)]
struct CatalogMatch<'a> {
    kind: &'static str,
    id: &'a str,
    description: String,
    #[serde(skip_serializing_if = "<[String]>::is_empty")]
    skills: &'a [String],
}

impl Catalog {
    pub(crate) fn validate(&self) -> Result<()> {
        let tasks = self.task_ids()?;
        let mut names = BTreeSet::new();
        for flow in &self.workflows {
            ensure!(
                names.insert(&flow.id),
                Error::already_exists(format!("duplicate workflow {}", flow.id))
            );
            flow.validate(&tasks)?;
            stage::validate(flow, &self.tasks)?;
        }
        Ok(())
    }

    fn skill_ids(&self) -> Result<BTreeSet<&str>> {
        let mut skills = BTreeSet::new();
        for skill in &self.skills {
            skill.validate()?;
            ensure!(
                skills.insert(skill.id.as_str()),
                Error::already_exists(format!("duplicate skill {}", skill.id))
            );
        }
        Ok(skills)
    }

    fn task_ids(&self) -> Result<BTreeSet<&str>> {
        let skills = self.skill_ids()?;
        let mut tasks = BTreeSet::new();
        for task in &self.tasks {
            task.validate(&skills)?;
            ensure!(
                tasks.insert(task.id.as_str()),
                Error::already_exists(format!("duplicate task {}", task.id))
            );
        }
        Ok(tasks)
    }

    /// Resolve one stage of a draft against current tasks and skills without starting a run.
    ///
    /// # Errors
    /// Rejects invalid definitions, unknown stages and unsupported workflow modes.
    pub fn preview(&self, workflow: &Workflow, stage: &str, mode: &str) -> Result<StagePreview> {
        workflow.validate(&self.task_ids()?)?;
        let items = self.checklist(workflow, mode, Some(stage))?;
        let assignments: Vec<_> = items
            .into_iter()
            .map(|mut item| {
                crate::discovery::add_instructions(&workflow.id, mode, &mut item.task);
                Instruction { action: item.action(&workflow.id).into(), item }
            })
            .collect();
        ensure!(
            !assignments.is_empty() || workflow.steps.iter().any(|step| step.name == stage),
            Error::invalid_argument(format!("unknown stage {stage}"))
                .field("stage", "unknown stage")
        );
        Ok(StagePreview { scope: scope(&workflow.id, mode), assignments })
    }

    /// Number the whole schedule before selecting a stage. Only selected tasks need their lessons.
    pub(crate) fn checklist(
        &self,
        flow: &Workflow,
        mode: &str,
        stage: Option<&str>,
    ) -> Result<Vec<Item>> {
        flow.validate_design()?;
        stage::validate(flow, &self.tasks)?;
        self.schedule(flow, mode)?
            .into_iter()
            .enumerate()
            .filter(|(_, (name, _, _))| stage.is_none_or(|selected| selected == *name))
            .map(|(index, entry)| self.pending(&flow.id, entry, index + 1))
            .collect()
    }

    fn schedule<'a>(&self, flow: &'a Workflow, mode: &str) -> Result<Vec<Assignment<'a>>> {
        let mut tasks = Vec::new();
        for step in stages(flow, mode)?.iter().filter(|step| step.included(&flow.id, mode)) {
            let ids = step.scheduled(mode);
            include(&mut tasks, step, ids);
            if ids.len() < step.tasks.len() {
                break;
            }
        }
        if mode == "plan" && needs_report(flow, &tasks, self) {
            tasks.push(("report", REPORT, false));
            tasks.push(("report", design::CONSOLIDATE, false));
        }
        Ok(tasks)
    }

    /// Freeze the task and its lessons together for this occurrence.
    fn pending(
        &self,
        name: &str,
        (stage, id, parallel): Assignment<'_>,
        position: usize,
    ) -> Result<Item> {
        let task = self.tasks.iter().find(|task| task.id == id);
        let task = task.with_context(|| {
            Error::failed_precondition(format!(
                "missing task {id}. Run `stopslop seed` to restore bundled tasks"
            ))
        })?;
        Ok(Item {
            position,
            operation: operation(name, id).map(str::to_owned),
            stage: stage.into(),
            parallel,
            marks: Vec::new(),
            task: task.clone(),
            lessons: lessons_for(self, task)?,
            status: "pending".into(),
            note: String::new(),
        })
    }

    /// Read one definition or compact summaries, optionally filtered by kind.
    ///
    /// # Errors
    /// An ID requires a kind. Invalid selectors are invalid arguments. A missing
    /// definition returns `NotFound`, while a list with no matches returns `[]`.
    pub fn inspect(&self, kind: Option<&str>, id: Option<&str>) -> Result<Value> {
        validate_kind(kind)?;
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

    /// Rank definitions with the local encoder or plain text.
    ///
    /// # Errors
    /// Invalid kind, inconsistent encoder or serialization error.
    pub fn search(&self, ranker: &Ranker, query: &Query<'_>, kind: Option<&str>) -> Result<Value> {
        validate_kind(kind)?;
        let skills = self.skills.iter().map(|skill| {
            let (heading, body) = skill.body.split_once('\n').unwrap_or((&skill.body, ""));
            let title = heading.trim_start_matches('#').trim();
            searchable("skill", &skill.id, title, body.to_owned(), &[])
        });
        let tasks = self.tasks.iter().map(|task| {
            let body = [&*task.when, &task.goal, &task.done, &task.example].join("\n\n");
            searchable("task", &task.id, &task.description, body, &task.skills)
        });
        let flows = self.workflows.iter().map(|flow| {
            let stages = flow
                .steps
                .iter()
                .map(|step| format!("{} · {}", step.name, step.tasks.join(", ")))
                .collect::<Vec<_>>()
                .join("\n\n");
            searchable("workflow", &flow.id, &flow.description, stages, &[])
        });
        let items = skills
            .chain(tasks)
            .chain(flows)
            .filter(|item| kind.is_none_or(|k| k == item.metadata.kind))
            .collect();
        Ok(serde_json::to_value(ranker.search(query, items)?)?)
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

fn searchable<'a>(
    kind: &'static str,
    id: &'a str,
    title: &str,
    body: String,
    skills: &'a [String],
) -> Record<CatalogMatch<'a>> {
    let title = text::flat(title);
    let description = title.chars().take(260).collect();
    Record {
        id: id.to_owned(),
        title,
        body,
        metadata: CatalogMatch { kind, id, description, skills },
    }
}

fn stages<'a>(flow: &'a Workflow, mode: &str) -> Result<&'a [Step]> {
    match mode {
        "full" | "plan" => Ok(&flow.steps),
        "review" if flow.id == "refactor" => flow.review_stages(),
        _ => bail!(
            Error::invalid_argument("use full, plan or review (refactor only)")
                .field("mode", "expected full, plan or review (refactor only)")
        ),
    }
}

fn include<'a>(tasks: &mut Vec<Assignment<'a>>, step: &'a Step, ids: &'a [String]) {
    if !ids.is_empty() {
        let name = step.name.as_str();
        tasks.extend(ids.iter().map(|id| (name, id.as_str(), step.parallel)));
        tasks.push((name, design::CONSOLIDATE, false));
    }
}

fn needs_report(flow: &Workflow, tasks: &[Assignment<'_>], catalog: &Catalog) -> bool {
    (is_setup(&flow.id)
        || matches!(flow.id.as_str(), "design" | "refactor" | design::SCOPE | design::UI))
        && tasks
            .iter()
            .rev()
            .find(|(_, id, _)| *id != design::CONSOLIDATE)
            .is_some_and(|(_, id, _)| *id != REPORT)
        && catalog.tasks.iter().any(|t| t.id == REPORT)
}

fn lessons_for(catalog: &Catalog, task: &Task) -> Result<Vec<Skill>> {
    task.skills
        .iter()
        .map(|id| {
            catalog
                .skills
                .iter()
                .find(|s| s.id == *id)
                .cloned()
                .context(Error::failed_precondition("missing skill"))
        })
        .collect()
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
            steps: vec![Step {
                parallel: false,
                name: "review".into(),
                tasks: vec!["evaluate/tests".into()],
            }],
        };
        let missing = rejected(workflow.validate(&BTreeSet::new()))?;
        assert_eq!(missing.kind, Kind::FailedPrecondition);
        assert!(missing.message.contains("evaluate/tests"));
        workflow.validate(&BTreeSet::from(["evaluate/tests"]))
    }
}
