//! Validate stage boundaries before allocating resources or starting delegates.
use crate::{
    Task,
    embedded::{Execution, Role},
    paths::identifier,
};
use anyhow::{Result, ensure};
use error::Error;
use globset::{Glob, GlobBuilder, GlobSetBuilder};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const COORDINATOR: &str = "coordinator";

/// Keep the schedule of runs frozen before single groups could finish directly.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) enum ReviewPolicy {
    #[default]
    EveryStage,
    ParallelGroups,
}

impl ReviewPolicy {
    pub(crate) fn required(self, stage: &Stage) -> bool {
        matches!(self, Self::EveryStage) || stage.groups.len() > 1
    }
}

/// A task ID or an occurrence with a local name for published outputs.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum TaskRef {
    /// Use the task ID as the local name.
    Id(String),
    /// Give an occurrence a distinct name.
    Alias {
        /// Task ID.
        task: String,
        /// Name used in this group.
        #[serde(rename = "as")]
        alias: String,
    },
}

impl TaskRef {
    /// ID in the catalog.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Id(id) | Self::Alias { task: id, .. } => id,
        }
    }

    /// Name used when referring to an output.
    #[must_use]
    pub fn alias(&self) -> &str {
        match self {
            Self::Id(id) | Self::Alias { alias: id, .. } => id,
        }
    }

    fn check_context(&self, context: Context, rules: &Execution) -> Result<()> {
        let id = self.id();
        ensure!(
            !rules.has(Role::LeadReview, id),
            Error::invalid_argument("consolidation runs automatically")
        );
        ensure!(
            !rules.has(Role::Independent, id) || context == Context::Blind,
            Error::invalid_argument("independent design needs a blind group")
        );
        Ok(())
    }

    fn bind<'a>(&'a self, task: &'a Task, tasks: &mut BTreeMap<&'a str, &'a Task>) -> Result<()> {
        if let Self::Alias { alias, .. } = self {
            identifier("as", alias, 1)?;
        }
        let alias = self.alias();
        ensure!(
            tasks.insert(alias, task).is_none(),
            Error::invalid_argument(format!(
                "duplicate task {alias}. Give repeated tasks distinct aliases"
            ))
        );
        Ok(())
    }
}

/// Which inputs a delegate may see.
#[derive(
    Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Context {
    /// Read or edit the stage checkout as required by the task outputs.
    #[default]
    Project,
    /// Only the sanitized requirements and design principles.
    Blind,
    /// The request and prior handoff, without a checkout.
    Report,
}

/// One delegate works through these tasks in order.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// Unique within the stage.
    pub name: String,
    /// What this assignment contributes.
    pub objective: String,
    /// Ordered task occurrences.
    pub tasks: Vec<TaskRef>,
    /// Defaults to project access.
    #[serde(default)]
    pub context: Context,
    /// Repository-relative file globs permitted to change. Empty means the whole project.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scope: Vec<String>,
    /// Output references such as "describe/scope.files". Omit to publish all, [] for none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publish: Option<Vec<String>>,
}

/// How the coordinator selects group snapshots.
#[derive(
    Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Consolidation {
    /// Integrate all groups, resolving conflicts in a separate checkout.
    #[default]
    Combine,
    /// Choose a single alternative after inspecting every group.
    Compare,
}

/// A decision the runner can verify from the preceding stage.
#[derive(
    Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// Ask for owner consent only if the published policy or lock would change.
    PolicyChanged,
}

/// Display text shared by a stage definition and its frozen run.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
pub struct StageHeading {
    /// Human-readable name shown in the workflow editor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// What this stage should accomplish.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// A group runs its tasks in order. Only parallel groups need a lead review.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    /// Stable identifier within the workflow.
    pub name: String,
    /// Name and purpose displayed to the user.
    #[serde(flatten)]
    pub heading: StageHeading,
    /// Independent assignments, all starting at the same commit.
    pub groups: Vec<Group>,
    /// Omit for an unconditional stage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<Condition>,
    /// How to join their output.
    #[serde(default)]
    pub consolidation: Consolidation,
}

impl Stage {
    pub(crate) fn lead_review(&self, task: &str) -> Group {
        Group {
            name: COORDINATOR.into(),
            objective: self.coordinator_objective().into(),
            context: Context::Report,
            tasks: vec![TaskRef::Id(task.into())],
            scope: Vec::new(),
            publish: None,
        }
    }

    fn coordinator_objective(&self) -> &'static str {
        match self.consolidation {
            Consolidation::Compare => {
                "Compare the groups against the same requirements. Explain which result to keep and why each other alternative was rejected."
            }
            Consolidation::Combine if self.groups.len() == 1 => {
                "Review the group's evidence against its objective. Record what passed, what changed and what should happen next."
            }
            Consolidation::Combine => {
                "Combine all groups' results. Resolve conflicts and verify the combined result against each group's objective."
            }
        }
    }

    pub(super) fn validate_condition(&self, prior: &[Self], rules: &Execution) -> Result<()> {
        if self.when == Some(Condition::PolicyChanged) {
            let proposes = |id: &&str| rules.has(Role::ProposePolicy, id);
            let proposals = prior.last().map(|stage| stage.tasks().filter(proposes).count());
            ensure!(
                self.tasks().eq([rules.task(Role::Consent)?])
                    && proposals == Some(1)
                    && !prior.iter().flat_map(Self::tasks).any(|t| rules.has(Role::DraftGoal, t)),
                Error::invalid_argument(
                    "policy_changed requires a policy proposal immediately before a policy-only approval"
                )
            );
        }
        Ok(())
    }

    pub(super) fn publishes_brief(&self, brief: &str) -> bool {
        let [group] = self.groups.as_slice() else { return false };
        let [task] = group.tasks.as_slice() else { return false };
        task.id() == brief
            && group
                .publish
                .as_ref()
                .is_none_or(|names| names.contains(&format!("{}.brief", task.alias())))
    }

    pub(super) fn report_group(&self) -> bool {
        matches!(self.groups.as_slice(), [group] if group.context == Context::Report)
    }

    pub(super) fn blind_pair(&self, independent: &str, primary: &[&str]) -> bool {
        self.consolidation == Consolidation::Combine
            && self.groups.len() == 2
            && self.groups.iter().any(|g| g.blind(&[independent]))
            && self.groups.iter().any(|g| g.blind(primary))
    }

    pub(super) fn read_only(&self, catalog: &[Task]) -> bool {
        self.tasks()
            .all(|id| Task::find(catalog, id).is_ok_and(|task| !task.approval() && !task.writes()))
    }

    pub(super) fn writes(&self, catalog: &[Task]) -> bool {
        self.groups.iter().any(|group| group.writable(catalog))
    }

    // Sibling groups cannot see each other's results.
    pub(super) fn validate_handoff(&self, workflow: &str, steps: &[&str]) -> Result<()> {
        let mut linked =
            self.groups.iter().filter(|g| g.tasks.iter().any(|t| steps.contains(&t.id())));
        ensure!(
            linked.nth(1).is_none(),
            Error::invalid_argument(format!(
                "dependent {workflow} tasks in {} need the same group or separate stages",
                self.name
            ))
            .at("stages")
        );
        Ok(())
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &str> {
        self.groups.iter().flat_map(|group| group.tasks.iter().map(TaskRef::id))
    }

    pub(super) fn validate(&self, catalog: &[Task], rules: &Execution) -> Result<()> {
        ensure!(!self.groups.is_empty(), Error::invalid_argument("a stage needs a group"));
        ensure!(
            self.consolidation != Consolidation::Compare || self.groups.len() > 1,
            Error::invalid_argument("compare requires at least two alternatives")
        );
        self.validate_groups(catalog, rules)
    }

    fn validate_groups(&self, catalog: &[Task], rules: &Execution) -> Result<()> {
        let mut names = BTreeSet::new();
        let mut approval = false;
        for group in &self.groups {
            group.validate_declaration(&mut names)?;
            let tasks = group.resolve(catalog, rules)?;
            approval |= tasks.values().any(|task| task.approval());
        }
        ensure!(
            !approval || self.tasks().count() == 1,
            Error::invalid_argument("approval requires a separate stage")
        );
        Ok(())
    }
}

impl Group {
    fn blind(&self, expected: &[&str]) -> bool {
        self.context == Context::Blind
            && self.tasks.iter().map(TaskRef::id).eq(expected.iter().copied())
            && self.publish.as_ref().is_none_or(|p| !p.is_empty())
    }

    fn validate_declaration<'a>(&'a self, names: &mut BTreeSet<&'a str>) -> Result<()> {
        identifier("group", &self.name, 1)?;
        ensure!(
            self.name != COORDINATOR && names.insert(&self.name),
            Error::invalid_argument(format!("reserved or duplicate group {}", self.name))
        );
        ensure!(
            !self.tasks.is_empty() && !self.objective.trim().is_empty(),
            Error::invalid_argument("a group needs an objective and tasks")
        );
        self.matcher().map(|_| ())
    }

    fn resolve<'a>(
        &'a self,
        catalog: &'a [Task],
        rules: &Execution,
    ) -> Result<BTreeMap<&'a str, &'a Task>> {
        let mut tasks = BTreeMap::new();
        for reference in &self.tasks {
            let task = Task::find(catalog, reference.id())?;
            reference.check_context(self.context, rules)?;
            reference.bind(task, &mut tasks)?;
            ensure!(
                self.context == Context::Project || !task.needs_checkout(),
                Error::invalid_argument(format!("{} needs a project checkout", task.id))
            );
        }
        self.validate_publish(&tasks)?;
        Ok(tasks)
    }

    fn validate_publish(&self, tasks: &BTreeMap<&str, &Task>) -> Result<()> {
        let mut seen = BTreeSet::new();
        for name in self.publish.iter().flatten() {
            let known = name.split_once('.').is_some_and(|(alias, output)| {
                tasks.get(alias).is_some_and(|task| task.outputs.contains_key(output))
            });
            ensure!(
                known && seen.insert(name),
                Error::invalid_argument(format!("unknown or repeated published output {name}"))
                    .at("publish")
            );
        }
        Ok(())
    }

    /// Coverage and edits use the same scope. An empty scope allows every path.
    pub(crate) fn matcher(&self) -> Result<impl Fn(&str) -> bool> {
        let mut globs = GlobSetBuilder::new();
        for path in &self.scope {
            globs.add(Self::scope_glob(path)?);
        }
        let paths = globs.build()?;
        Ok(move |path: &str| paths.is_empty() || paths.is_match(path))
    }

    fn scope_glob(path: &str) -> Result<Glob> {
        ensure!(
            !path.is_empty()
                && !path.starts_with('/')
                && !path.contains('\\')
                && !path.split('/').any(|p| matches!(p, ".." | ".git" | ".")),
            Error::invalid_argument("use repository-relative scope globs")
        );
        Ok(GlobBuilder::new(path)
            .literal_separator(true)
            .build()
            .map_err(|e| Error::invalid_argument(e.to_string()).at("scope"))?)
    }

    pub(crate) fn writable(&self, catalog: &[Task]) -> bool {
        self.tasks.iter().any(|r| Task::find(catalog, r.id()).is_ok_and(Task::writes))
    }
}
