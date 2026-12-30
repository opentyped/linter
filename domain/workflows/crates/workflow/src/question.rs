//! Tool contracts shared by MCP and the tool explorer.
use crate::{
    Assignment, Changes, Claim, Consolidate, Context, Project, ReadOutput, Run, Start, Submit,
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json, to_value};
use std::collections::BTreeSet;
use std::path::Path;

/// Workflow operations available to agents. Approval and application belong to the owner.
#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Question {
    /// Start a workflow the user selected. Present choices from `catalog_read` with kind workflow and wait for a choice.
    /// Include the request and constraints. The run freezes definitions and the Git baseline. Delegate only ready assignments.
    WorkflowStart(#[schemars(transform = command_bounds)] Start),
    /// Resume a run by ID or omit run for the latest. Inspect stages, assignment IDs, attempts and output IDs.
    /// Give each ready group and coordinator a separate agent. Ask the owner to approve proposals and apply the final result in the UI or CLI.
    WorkflowStatus {
        /// Positive run ID.
        #[schemars(range(min = 1))]
        run: Option<i64>,
    },
    /// Read the current task, instructions, skills, scope and output contracts without claiming work.
    /// For blind assignments use a fresh agent with only the brief. If approval is required, show the proposal to the owner and wait.
    WorkflowBrief {
        /// Assignment ID from the run.
        assignment: String,
    },
    /// Claim a ready assignment or resume with the same agent. Follow the returned brief.
    /// Work only in the assigned checkout. Pass its assignment ID to code, architecture, document, annotation and catalog tools.
    WorkflowClaim(Claim),
    /// Submit the current task's named outputs at the position from the brief. Git captures the patch.
    /// Give a reason for each omitted optional output, or send only a blocker with assignment and position.
    /// Inspect the verdict and read the next brief before continuing.
    WorkflowSubmit(#[schemars(transform = command_bounds)] Submit),
    /// As the claimed coordinator, inspect each group's outputs and diff, resolve conflicts and verify the combined result.
    /// Include a review for every group and a handoff for the next stage or the owner.
    WorkflowConsolidate(Consolidate),
    /// Inspect changes for a run, a stage or one assignment. Use summary for changed paths.
    /// Continue with next as the byte offset until next is null.
    WorkflowDiff(#[schemars(transform = command_bounds)] Changes),
    /// Read a recorded output by ID from a brief or run. Continue with next as the byte offset until next is null.
    WorkflowOutput(#[schemars(transform = command_bounds)] ReadOutput),
}

// Command DTOs are shared with other transports. Publish their numeric bounds to MCP clients.
fn command_bounds(schema: &mut schemars::Schema) {
    let Some(fields) = schema.get_mut(Question::PROPERTIES).and_then(Value::as_object_mut) else {
        return;
    };
    for key in ["previous_run", "position", "run", "stage", "output"] {
        if let Some(field) = fields.get_mut(key) {
            field["minimum"] = Value::from(1);
        }
    }
    if let Some(limit) = fields.get_mut("limit") {
        limit["minimum"] = Value::from(4);
        limit["maximum"] = Value::from(65_536);
    }
}

impl Question {
    /// JSON Schema key for the named fields of an object.
    // stopslop:allow once -- JSON Schema and Maven use this field independently.
    pub const PROPERTIES: &str = "properties";
    /// Input shared by workflow operations and checkout selectors.
    pub const ASSIGNMENT: &str = "assignment";

    /// Execute within a single project.
    ///
    /// # Errors
    /// Invalid input, transition, reference, or storage errors.
    pub fn answer(self, directory: &Path) -> Result<Value> {
        let project = Project::open(directory)?;
        Ok(match self {
            Self::WorkflowStart(start) => to_value(start.execute(&project)?)?,
            Self::WorkflowStatus { run } => to_value(project.status(run)?)?,
            Self::WorkflowBrief { assignment } => to_value(project.brief(&assignment)?)?,
            Self::WorkflowClaim(claim) => to_value(claim.execute(&project)?)?,
            Self::WorkflowSubmit(submit) => {
                let run = submit.execute(&project)?;
                let item = submitted(&run, &submit.assignment)?;
                if item.mandate.context == Context::Blind {
                    receipt(item, submit.position)?
                } else {
                    to_value(run)?
                }
            }
            Self::WorkflowConsolidate(consolidate) => to_value(consolidate.execute(&project)?)?,
            Self::WorkflowDiff(changes) => to_value(changes.execute(&project)?)?,
            Self::WorkflowOutput(read) => to_value(read.execute(&project)?)?,
        })
    }
}

// Consolidation can advance to the next stage or finish the run. Search by assignment ID.
fn submitted<'a>(run: &'a Run, id: &str) -> Result<&'a Assignment> {
    run.stages
        .iter()
        .flat_map(|stage| &stage.assignments)
        .find(|item| item.id == id)
        .context("missing submitted assignment")
}

/// Only the result of the submitted occurrence. Never serialize a run and redact it afterwards.
fn receipt(item: &Assignment, position: usize) -> Result<Value> {
    let attempt = item
        .tasks
        .iter()
        .find(|task| task.position == position)
        .and_then(|task| task.attempts.last())
        .context("missing verdict for submitted position")?;
    Ok(json!({
        (Question::ASSIGNMENT): item.id, "position": position, "verdict": attempt.verdict,
        "complete": item.status == "complete"
    }))
}

/// A live claim and the group changes visible to its coordinator.
pub struct Delegate<'a> {
    project: &'a Project,
    id: &'a str,
    run: i64,
    redact_request: bool,
    groups: BTreeSet<String>,
    /// Whether this delegate has a checkout.
    pub checkout: bool,
    /// Whether this task can change its checkout.
    pub writable: bool,
}

impl Question {
    /// Resolve a delegate again for each operation. A ready, blocked or finished claim grants no access.
    ///
    /// # Errors
    /// The assignment must be claimed in the active stage of a live run.
    pub fn delegate<'a>(project: &'a Project, id: &'a str) -> Result<Delegate<'a>> {
        let (run, frozen) = project.locate(id)?;
        let unavailable = || Error::permission_denied("a live claimed assignment is required");
        ensure!(run.header.status == "active", unavailable());
        let stage = run.current()?;
        let item = stage.assignment(id)?;
        ensure!(
            item.agent.is_some() && matches!(item.status.as_str(), "active" | "conflict"),
            unavailable()
        );
        let mut groups = BTreeSet::new();
        if item.coordinator() {
            for group in stage.assignments.iter().filter(|a| !a.coordinator()) {
                groups.insert(group.id.clone());
            }
        }
        // Report tasks and first-stage blind tasks otherwise inherit the raw owner prompt.
        let redact_request = match item.mandate.context {
            Context::Blind => stage.position == 1,
            Context::Report => true,
            Context::Project => false,
        };
        let writable = if item.coordinator() {
            item.writable(stage, &frozen)?
        } else {
            crate::Task::find(&frozen.catalog.tasks, &item.pending()?.task)?.writes()
        };
        Ok(Delegate {
            project,
            id,
            run: run.header.id,
            redact_request,
            groups,
            writable,
            checkout: item.worktree.is_some(),
        })
    }
}

impl Delegate<'_> {
    /// Whether this delegate reviews the groups in its stage.
    #[must_use]
    pub fn coordinator(&self) -> bool {
        !self.groups.is_empty()
    }

    fn brief(&self) -> Result<Value> {
        let mut brief = self.project.brief(self.id)?;
        if self.redact_request {
            brief.request.clear();
        }
        Ok(to_value(brief)?)
    }

    /// Execute only within the current assignment and its declared inputs.
    ///
    /// # Errors
    /// Reject other operations, IDs outside the brief and invalid submissions.
    pub fn answer(self, question: Question) -> Result<Value> {
        let id = self.id;
        let denied = || Error::permission_denied("outside the claimed assignment");
        match question {
            Question::WorkflowBrief { assignment } if assignment == id => self.brief(),
            Question::WorkflowOutput(read) => {
                ensure!(
                    self.project.brief(id)?.inputs.values().any(|a| a.id == read.output),
                    denied()
                );
                Ok(to_value(read.execute(self.project)?)?)
            }
            Question::WorkflowSubmit(submit) if submit.assignment == id => {
                receipt(submitted(&submit.execute(self.project)?, id)?, submit.position)
            }
            Question::WorkflowConsolidate(command)
                if self.coordinator() && command.assignment == id =>
            {
                receipt(submitted(&command.execute(self.project)?, id)?, 1)
            }
            Question::WorkflowDiff(changes) if self.coordinator() => {
                ensure!(
                    changes.run == self.run
                        && changes.stage.is_none()
                        && changes
                            .assignment
                            .as_ref()
                            .is_some_and(|group| self.groups.contains(group)),
                    denied()
                );
                Ok(to_value(changes.execute(self.project)?)?)
            }
            _ => Err(denied().into()),
        }
    }
}
