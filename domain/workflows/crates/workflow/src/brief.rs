//! Task instructions and output references for a single delegate.
use crate::{
    Artifact, Assignment, Consolidation, Context, Run, Skill, StageState, Task, catalog::execution,
    embedded::Role, run::Frozen, stage::ReviewPolicy,
};
use anyhow::{Context as _, Result};
use error::Error;
use hash::Sha256;
use serde::Serialize;
use serde_json::{Value, json};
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
    /// Previous stage and this group's completed tasks, by output name.
    pub inputs: BTreeMap<String, Artifact>,
    /// Group assignments and declared omissions, for the lead review only.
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
    // Report and initial blind tasks can only use published material.
    #[serde(skip)]
    private_request: bool,
    /// One-based task ordinal.
    pub position: usize,
    /// Task and its schema.
    pub task: Task,
    /// Assigned lessons followed by preloaded skills for project work.
    pub skills: Vec<Skill>,
    /// The delegate can find older published results through `workflow_inputs`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub earlier_inputs: bool,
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
    pub(crate) fn answer(self, skill: Option<&str>, example: bool) -> Result<Value> {
        match (skill, example) {
            (Some(_), true) => {
                Err(Error::invalid_argument("choose either a skill or the worked example").into())
            }
            (None, true) => Ok(json!({"example": self.current.task.example})),
            (Some(id), false) => self.current.lesson(id),
            (None, false) => Ok(serde_json::to_value(self.for_delegate())?),
        }
    }

    /// Remove the owner's private prompt from report tasks and first-stage blind designs.
    /// A later blind design already carries a published requirements brief.
    #[must_use]
    pub fn for_delegate(mut self) -> Self {
        if self.current.private_request {
            self.request.clear();
        }
        self
    }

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
        let current_task =
            TaskBrief::pending(frozen, item, current.position, inputs.earlier, || {
                inputs.digest(run, current, item)
            })?;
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
    fn lesson(&self, id: &str) -> Result<Value> {
        let lesson = self
            .skills
            .iter()
            .find(|s| s.id == id)
            .context(Error::not_found("choose a skill listed in this task's brief"))?;
        Ok(json!({"skill": lesson}))
    }

    fn pending(
        frozen: &Frozen,
        item: &Assignment,
        stage: usize,
        earlier_inputs: bool,
        consent: impl FnOnce() -> String,
    ) -> Result<Self> {
        let pending = item.pending()?;
        let task = Task::find(&frozen.catalog.tasks, &pending.task)?;
        Ok(Self {
            private_request: match item.mandate.context {
                Context::Blind => stage == 1,
                Context::Report => true,
                Context::Project => false,
            },
            position: pending.position,
            task: task.clone(),
            skills: frozen.catalog.lessons(task, item.mandate.context)?,
            earlier_inputs,
            instruction: Self::instruction(item, task, pending.position),
            approval: task.approval().then(consent),
        })
    }
}

impl Workspace {
    fn new(item: &Assignment, conflicts: Vec<String>) -> Self {
        Self { worktree: item.worktree.clone(), scope: item.mandate.scope.clone(), conflicts }
    }
}

/// How every group hands in its work. A coordinator consolidates instead.
const SUBMIT: &str = "\
- Blocked? Send `blocked` with your question instead of outputs and tell the lead. Retry a rejection at the same position.\n\
- Read `workflow_brief` for the next task or report completion to the lead.";

const COORDINATE: &str = "\
You are the main agent. Read each group's results with `workflow_output`. For code changes, inspect `workflow_diff` with the run and group assignment IDs.\n\n\
- Call `workflow_consolidate` with this assignment, one review per group name in `reviews` and a `handoff` containing `decision`, `action` and `next`. Check the next stage with `workflow_status`.\n\
- If blocked, call `workflow_submit` with the assignment, position and `blocked` question, then stop.";

impl TaskBrief {
    fn instruction(item: &Assignment, task: &Task, position: usize) -> String {
        if task.approval() {
            return "Show the user the exact proposals and their consequences. Only the user can approve this digest in the UI or CLI.".into();
        }
        if item.coordinator() {
            return Coordination::instructions(&item.status);
        }
        Self::submission(item, task, position)
    }

    fn submission(item: &Assignment, task: &Task, position: usize) -> String {
        let place = Self::access(item.mandate.context, task.writes());
        let fields = Self::arguments(task);
        let mut instructions = format!(
            "{place}\n\n- Call `workflow_submit(assignment=\"{}\", position={position}, outputs={{{fields}}})`.\n{SUBMIT}",
            item.id
        );
        if task.outputs.values().any(|output| output.optional) {
            instructions.push_str(
                "\n- For each skipped optional output, put its name and reason in `omitted`.",
            );
        }
        instructions
    }

    fn access(context: Context, writes: bool) -> &'static str {
        match context {
            Context::Blind => {
                "Design independently from this brief, its assigned skills and published inputs. Keep repository files, prior discussions and other proposals closed. Use only the workflow tools listed here."
            }
            Context::Report => {
                "Use only this brief and its published inputs. There is no checkout."
            }
            Context::Project if writes => {
                "First call `catalog_read(kind=\"skill\", id=\"preload/subagent\")` if you have not already. Edit only in the assigned checkout and scope. Pass the assignment instead of a directory when supported. Remove your build outputs before submitting. Leave edits uncommitted."
            }
            Context::Project => {
                "First call `catalog_read(kind=\"skill\", id=\"preload/subagent\")` if you have not already. Use only the assigned checkout when provided. Pass the assignment instead of a directory when supported. Change no files."
            }
        }
    }

    fn arguments(task: &Task) -> String {
        task.outputs
            .iter()
            .filter_map(|(name, output)| {
                output.argument_type().map(|kind| format!("{name}: <{kind}>"))
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

impl Coordination {
    fn instructions(status: &str) -> String {
        if status == "conflict" {
            format!(
                "{COORDINATE}\n- Resolve the listed conflicts in the checkout, stage the resolved paths with `git add` and resume `workflow_claim` with the same agent."
            )
        } else {
            COORDINATE.into()
        }
    }
}

/// Resolve references in workflow order before sorting by name for display and approval.
#[derive(Default)]
pub(crate) struct Inputs {
    pub artifacts: BTreeMap<String, Artifact>,
    brief: Option<String>,
    earlier: bool,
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
        if brief.size > 2_048 {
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
        let mut inputs = Self::available(run, frozen, current, item)?;
        // Old consent digests include the full set of published inputs.
        if matches!(frozen.review, ReviewPolicy::EveryStage)
            && item.tasks.iter().any(|task| task.approval)
        {
            return Ok(inputs);
        }
        let previous = run.stages[..current.position - 1].iter().rfind(|s| s.status == "complete");
        let available = inputs.artifacts.len();
        inputs.artifacts.retain(|name, _| {
            let stage = name.split('.').next();
            stage == Some(&current.name)
                || stage == previous.map(|s| s.name.as_str())
                || inputs.brief.as_ref() == Some(name)
        });
        inputs.earlier = inputs.artifacts.len() != available;
        Ok(inputs)
    }

    // Both discovery and reads use the same publication, selection and blind-design filters.
    pub(crate) fn available(
        run: &Run,
        frozen: &Frozen,
        current: &StageState,
        item: &Assignment,
    ) -> Result<Self> {
        // Consent never contributes to its own proposal.
        let consent = item.tasks.iter().any(|t| t.approval);
        let last = current.position - usize::from(consent);
        let mut inputs = Self::default();
        for stage in run.stages.iter().take(last) {
            for group in stage.visible_to(item) {
                let publish = if stage.position == current.position || group.coordinator() {
                    None
                } else {
                    group.definition(stage, frozen)?.publish.as_deref()
                };
                let blind = item.mandate.context == Context::Blind && group.id != item.id;
                inputs.append(&stage.name, group, blind, publish)?;
            }
        }
        Ok(inputs)
    }

    pub(crate) fn lookup(&self, query: Option<&str>, offset: usize) -> Value {
        const PAGE: usize = 12;
        let search = query.unwrap_or_default().trim().to_lowercase();
        let mut matches: Vec<_> =
            self.artifacts.iter().filter(|(name, _)| name.contains(&search)).collect();
        matches.sort_by_key(|(_, artifact)| std::cmp::Reverse(artifact.id));
        let next = offset.saturating_add(PAGE);
        let page: Vec<_> = matches.iter().skip(offset).take(PAGE)
            .map(|(name, artifact)| json!({"name": name, "id": artifact.id, "kind": artifact.kind, "size":artifact.size}))
            .collect();
        json!({"inputs":page, "next": (next < matches.len()).then_some(next)})
    }

    fn append(
        &mut self,
        stage: &str,
        group: &Assignment,
        blind: bool,
        allowed: Option<&[String]>,
    ) -> Result<()> {
        let brief_id = execution()?.task(Role::Brief)?;
        let accepted = group.tasks.iter().filter_map(|task| Some((task, task.accepted()?)));
        for (task, result) in accepted {
            for artifact in &result.outputs {
                let reference = format!("{}.{}", task.alias, artifact.name);
                let published = allowed.is_none_or(|names| names.contains(&reference));
                let brief = task.task == brief_id && artifact.name == "brief";
                if published && (!blind || brief) {
                    let key = format!("{stage}.{}.{reference}", group.name);
                    self.include(key, artifact, blind);
                }
            }
        }
        Ok(())
    }

    fn include(&mut self, key: String, artifact: &Artifact, blind: bool) {
        // A blind reader sees only the latest published requirements brief.
        if blind && let Some(old) = self.brief.replace(key.clone()) {
            self.artifacts.remove(&old);
        }
        self.artifacts.insert(key, artifact.clone());
    }
}
