//! Definition previews use the same tasks and skills selected for execution.
use crate::{Catalog, Context, Skill, Task, Workflow, builtin};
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
        let mut assign = |id, group: &str, objective: &str, context, position| -> Result<()> {
            let task = Task::find(&catalog.tasks, id)?;
            assignments.push(Instruction {
                group: group.into(),
                objective: objective.into(),
                position,
                lessons: catalog.lessons(task, context)?,
                task: task.clone(),
            });
            Ok(())
        };
        for group in &stage.groups {
            for (i, item) in group.tasks.iter().enumerate() {
                assign(item.id(), &group.name, &group.objective, group.context, i + 1)?;
            }
        }
        assign(
            builtin::CONSOLIDATE,
            crate::stage::COORDINATOR,
            stage.coordinator_objective(),
            Context::Report,
            1,
        )?;
        Ok(Self { scope: format!("{} · {mode}", flow.description), assignments })
    }
}
