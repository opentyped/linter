//! Definition previews use the same tasks and skills selected for execution.
use crate::{
    Catalog, Group, Skill, Task, Workflow, catalog::execution, embedded::Role, stage::ReviewPolicy,
};
use anyhow::Result;
use serde::Serialize;

/// What each agent sees in the selected stage before a run starts.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct StagePreview {
    /// Scope of this run mode.
    pub scope: String,
    /// Ordered tasks per group, followed by the lead review when required.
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
    /// Compact output requirements for a preview without a recorded message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_guide: Option<String>,
    /// Actual instructions sent to the agent. Absent for drafts and tasks with no recorded claim.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub markdown: Option<String>,
}

impl StagePreview {
    /// Preview the draft stage without running or saving it.
    ///
    /// # Errors
    /// The stage is unknown, the mode is invalid or a resource is missing.
    pub fn preview(catalog: &Catalog, flow: &Workflow, stage: &str, mode: &str) -> Result<Self> {
        flow.validate(&catalog.tasks, &Catalog::builtin()?.workflows, execution()?)?;
        let flow = flow.schedule(&catalog.tasks, mode, execution()?)?;
        Self::frozen(catalog, &flow, stage, mode, ReviewPolicy::ParallelGroups)
    }

    pub(crate) fn frozen(
        catalog: &Catalog,
        flow: &Workflow,
        stage: &str,
        mode: &str,
        review: ReviewPolicy,
    ) -> Result<Self> {
        let Some(stage) = flow.stages.iter().find(|s| s.name == stage) else {
            return Ok(Self {
                scope: format!("Stage excluded from {mode} mode."),
                assignments: Vec::new(),
            });
        };
        let mut preview =
            Self { scope: format!("{} · {mode}", flow.description), assignments: Vec::new() };
        let lead = if review.required(stage) {
            Some(stage.lead_review(execution()?.task(Role::LeadReview)?))
        } else {
            None
        };
        for group in stage.groups.iter().chain(&lead) {
            preview.add_group(catalog, group)?;
        }
        Ok(preview)
    }

    fn add_group(&mut self, catalog: &Catalog, group: &Group) -> Result<()> {
        for (index, item) in group.tasks.iter().enumerate() {
            let task = Task::find(&catalog.tasks, item.id())?;
            self.assignments.push(Instruction {
                group: group.name.clone(),
                objective: group.objective.clone(),
                position: index + 1,
                markdown: None,
                output_guide: None,
                lessons: catalog.lessons(task, group.context)?,
                task: task.clone(),
            });
        }
        Ok(())
    }
}
