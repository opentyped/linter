//! Definition previews use the same tasks and skills selected for execution.
use crate::{Catalog, Skill, Task, Workflow, builtin};
use anyhow::Result;
use serde::Serialize;

/// What each agent sees in the selected stage before a run starts.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct StagePreview {
    /// Scope of this run mode.
    pub scope: String,
    /// Ordered task previews grouped by delegate, then the coordinator.
    pub assignments: Vec<Instruction>,
}

/// A task's contract and lessons, scoped to a single delegate.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Instruction {
    /// Group or coordinator.
    pub group: String,
    /// Work assigned to this agent.
    pub objective: String,
    /// Position inside the group.
    pub position: usize,
    /// Full task, including its output schema.
    pub task: Task,
    /// Required skills.
    pub lessons: Vec<Skill>,
}

impl StagePreview {
    /// Preview the draft stage without running or saving it.
    ///
    /// # Errors
    /// The stage is unknown, the mode is invalid or a resource is missing.
    pub fn preview(catalog: &Catalog, flow: &Workflow, stage: &str, mode: &str) -> Result<Self> {
        flow.validate(&catalog.tasks)?;
        let flow = flow.schedule(&catalog.tasks, mode)?;
        Self::frozen(catalog, &flow, stage, mode)
    }

    pub(crate) fn frozen(
        catalog: &Catalog,
        flow: &Workflow,
        stage: &str,
        mode: &str,
    ) -> Result<Self> {
        let Some(stage) = flow.stages.iter().find(|s| s.name == stage) else {
            return Ok(Self {
                scope: format!("Stage excluded from {mode} mode."),
                assignments: Vec::new(),
            });
        };
        let mut assignments = Vec::new();
        for group in &stage.groups {
            for (i, item) in group.tasks.iter().enumerate() {
                let lesson =
                    Instruction::new(catalog, item.id(), &group.name, &group.objective, i + 1)?;
                assignments.push(lesson);
            }
        }
        assignments.push(Instruction::new(
            catalog,
            builtin::CONSOLIDATE,
            crate::stage::COORDINATOR,
            stage.coordinator_objective(),
            1,
        )?);
        Ok(Self { scope: format!("{} · {mode}", flow.description), assignments })
    }
}

impl Instruction {
    fn new(
        catalog: &Catalog,
        id: &str,
        group: &str,
        objective: &str,
        position: usize,
    ) -> Result<Self> {
        let task = Task::find(&catalog.tasks, id)?;
        Ok(Self {
            group: group.into(),
            objective: objective.into(),
            position,
            lessons: catalog.lessons(task)?,
            task: task.clone(),
        })
    }
}
