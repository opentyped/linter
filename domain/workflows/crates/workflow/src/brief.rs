//! Task instructions and output references for a single delegate.
use crate::{
    Artifact, Assignment, Consolidation, Context, Run, Skill, StageState, Task, builtin,
    run::Frozen,
};
use anyhow::{Context as _, Result};
use error::Error;
use hash::Sha256;
use serde::Serialize;
use serde_json::json;
use std::{collections::BTreeMap, path::Path};

/// Inputs for a single delegate. No hidden or unrelated group submissions are expanded.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct Brief {
    /// Parent run.
    pub run: i64,
    /// Which assignment to submit to.
    pub assignment: String,
    /// User requirements. Blind tasks receive only the approved brief.
    pub request: String,
    /// Stage name.
    pub stage: String,
    /// Intended outcome.
    pub objective: String,
    /// Pending task, lessons and instructions.
    #[serde(flatten)]
    pub current: TaskBrief,
    /// Checkout constraints and outstanding conflicts.
    #[serde(flatten)]
    pub workspace: Workspace,
    /// Prior stage and task results by qualified output name.
    pub inputs: BTreeMap<String, Artifact>,
    /// Group assignments and declared omissions, for the coordinator only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coordination: Option<Coordination>,
}

/// Group results that cannot be inferred from artifact references.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct Coordination {
    /// Combine all contributions or select one alternative.
    pub strategy: Consolidation,
    /// Chosen group after claiming a comparison.
    pub selected: Option<String>,
    /// Named assignment IDs for inspecting each group's changes.
    pub groups: BTreeMap<String, String>,
    /// Accepted omission reasons by group, task alias and output.
    pub omitted: BTreeMap<String, String>,
}

impl Coordination {
    fn new(stage: &StageState, owner: &Assignment) -> Self {
        let mut groups = BTreeMap::new();
        let mut omitted = BTreeMap::new();
        for group in stage.assignments.iter().filter(|g| !g.coordinator()) {
            groups.insert(group.name.clone(), group.id.clone());
            for task in &group.tasks {
                for (name, reason) in task.omissions() {
                    let key = format!("{}.{}.{name}", group.name, task.alias);
                    omitted.insert(key, reason.to_owned());
                }
            }
        }
        Self {
            strategy: stage.consolidation,
            selected: owner.checkpoint.selected.clone(),
            groups,
            omitted,
        }
    }
}

/// A task occurrence and the conditions for submitting it.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct TaskBrief {
    /// One-based task ordinal.
    pub position: usize,
    /// Task and its schema.
    pub task: Task,
    /// Assigned lessons followed by preloaded skills for project work.
    pub skills: Vec<Skill>,
    /// The next action or any blockers.
    pub instruction: String,
    /// Required exact owner approval, when applicable.
    pub approval: Option<String>,
}

/// The delegate's checkout, when one is required.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct Workspace {
    /// Working directory, if source access is permitted.
    pub worktree: Option<String>,
    /// Repository-relative scope.
    pub scope: Vec<String>,
    /// Paths requiring conflict resolution, if any.
    pub conflicts: Vec<String>,
}

impl Brief {
    pub(crate) fn build(
        root: &Path,
        run: &Run,
        frozen: &Frozen,
        item: &Assignment,
        conflicts: Vec<String>,
    ) -> Result<Self> {
        let current = run.current()?;
        let inputs = Inputs::collect(run, frozen, current, item)?;
        let request = inputs.request(root, run, current, item)?;
        let current_task = TaskBrief::pending(frozen, item, || inputs.digest(run, current, item))?;
        Ok(Self {
            run: run.header.id,
            assignment: item.id.clone(),
            stage: current.name.clone(),
            request,
            objective: item.mandate.objective.clone(),
            inputs: inputs.artifacts,
            coordination: item.coordinator().then(|| Coordination::new(current, item)),
            current: current_task,
            workspace: Workspace::new(item, conflicts),
        })
    }
}

impl TaskBrief {
    fn pending(
        frozen: &Frozen,
        item: &Assignment,
        consent: impl FnOnce() -> String,
    ) -> Result<Self> {
        let pending = item.pending()?;
        let task = Task::find(&frozen.catalog.tasks, &pending.task)?;
        Ok(Self {
            position: pending.position,
            task: task.clone(),
            skills: frozen.catalog.lessons(task, item.mandate.context)?,
            instruction: instruction(item, task).into(),
            approval: task.approval().then(consent),
        })
    }
}

impl Workspace {
    fn new(item: &Assignment, conflicts: Vec<String>) -> Self {
        Self { worktree: item.worktree.clone(), scope: item.mandate.scope.clone(), conflicts }
    }
}

fn instruction(item: &Assignment, task: &Task) -> &'static str {
    if task.approval() {
        "Show the owner the exact proposals and their consequences. Only the owner can approve this digest in the UI or CLI."
    } else if item.coordinator() {
        "Inspect each group's outputs and diff. Record a review for every group, then submit the decision, action and next step."
    } else if item.mandate.context == Context::Blind {
        "Use a fresh agent. Provide only the brief, the assigned task and its lessons. Do not inspect source, prior discussions or sibling designs."
    } else if item.mandate.context == Context::Report {
        "Use the supplied task inputs. This assignment has no source checkout."
    } else if task.writes() {
        "Work only in the assigned checkout. Leave changes there for capture. Submit the named outputs and explain omitted optional results."
    } else {
        "Inspect the baseline without changes. Submit the declared outputs. Other reviewers share this checkout."
    }
}

/// Resolve references in workflow order before sorting by name for display and approval.
#[derive(Default)]
pub(crate) struct Inputs {
    pub artifacts: BTreeMap<String, Artifact>,
    brief: Option<String>,
}

impl Inputs {
    fn request(
        &self,
        root: &Path,
        run: &Run,
        stage: &StageState,
        item: &Assignment,
    ) -> Result<String> {
        if item.mandate.context != Context::Blind || stage.position == 1 {
            return Ok(run.header.request.clone());
        }
        let key = self.brief.as_ref().context(Error::failed_precondition(
            "blind design needs a published requirements brief",
        ))?;
        let brief = &self.artifacts[key];
        if brief.size > 32_768 {
            return Ok(format!("Read the sanitized brief by output ID {}.", brief.id));
        }
        Ok(brief.read_json(root)?.to_string())
    }

    pub(crate) fn digest(&self, run: &Run, stage: &StageState, item: &Assignment) -> String {
        let material = json!([run.header.id, stage.baseline, item.id, self.artifacts]);
        Sha256::of(material.to_string().as_bytes()).to_string()
    }

    pub(crate) fn collect(
        run: &Run,
        frozen: &Frozen,
        current: &StageState,
        item: &Assignment,
    ) -> Result<Self> {
        // Consent never contributes to its own proposal.
        let consent = item.tasks.iter().any(|t| t.task == builtin::APPROVAL);
        let last = current.position - usize::from(consent);
        let mut inputs = Self::default();
        for stage in run.stages.iter().take(last) {
            for group in stage.visible_to(item) {
                let publish = if stage.position == current.position || group.coordinator() {
                    None
                } else {
                    frozen.group(stage, group)?.publish.as_deref()
                };
                let blind = item.mandate.context == Context::Blind && group.id != item.id;
                inputs.append(&stage.name, group, blind, publish);
            }
        }
        Ok(inputs)
    }

    fn append(&mut self, stage: &str, group: &Assignment, blind: bool, allowed: Option<&[String]>) {
        let accepted = group.tasks.iter().filter_map(|task| Some((task, task.accepted()?)));
        for (task, result) in accepted {
            for artifact in &result.outputs {
                let reference = format!("{}.{}", task.alias, artifact.name);
                let published = allowed.is_none_or(|names| names.contains(&reference));
                let brief = task.task == builtin::REQUIREMENTS && artifact.name == "brief";
                if published && (!blind || brief) {
                    let key = format!("{stage}.{}.{reference}", group.name);
                    self.include(key, artifact, blind);
                }
            }
        }
    }

    fn include(&mut self, key: String, artifact: &Artifact, blind: bool) {
        // A blind reader sees only the latest published requirements brief.
        if blind && let Some(old) = self.brief.replace(key.clone()) {
            self.artifacts.remove(&old);
        }
        self.artifacts.insert(key, artifact.clone());
    }
}
