//! A workflow validates every handoff before any stage may start.
use crate::embedded::{Constraints, Execution, Role, Sequence, SetupKind};
use crate::{Context, Stage, Task, TaskRef, paths::identifier};
use anyhow::{Context as _, Result, bail, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Ordered stage definitions.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    /// Short name for starting a run.
    pub id: String,
    /// When to choose this workflow.
    pub description: String,
    /// Each stage receives the previous stage's approved result.
    pub stages: Vec<Stage>,
}

impl Workflow {
    pub(super) fn find<'a>(workflows: &'a [Self], id: &str) -> Result<&'a Self> {
        workflows
            .iter()
            .find(|flow| flow.id == id)
            .with_context(|| Error::not_found(format!("unknown workflow {id}")))
    }

    pub(crate) fn validate(
        &self,
        catalog: &[Task],
        defaults: &[Self],
        rules: &Execution,
    ) -> Result<()> {
        self.validate_stages(catalog, rules)?;
        if let Some(template) = self.template(defaults, rules)? {
            Design::read(template, rules, catalog)?.validate(self)?;
        }
        if let Some(through) = &rules.policy(&self.id).review_through {
            self.check_review(self.review(through)?, catalog, rules)?;
        }
        Ok(())
    }

    pub(crate) fn occurrences(&self) -> impl Iterator<Item = (&Stage, &crate::Group, &TaskRef)> {
        self.stages.iter().flat_map(|stage| {
            stage
                .groups
                .iter()
                .flat_map(move |group| group.tasks.iter().map(move |task| (stage, group, task)))
        })
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &str> {
        self.occurrences().map(|(_, _, task)| task.id())
    }

    fn template<'a>(&self, defaults: &'a [Self], rules: &Execution) -> Result<Option<&'a Self>> {
        if rules.policy(&self.id).sequence != Sequence::Free {
            return Ok(Some(Self::find(defaults, &self.id)?));
        }
        if !self.tasks().any(|id| rules.has(Role::Edit, id)) {
            return Ok(None);
        }
        defaults
            .iter()
            .find(|f| rules.policy(&f.id).sequence == Sequence::Reference)
            .map(Some)
            .context("missing design reference for edits")
    }

    fn validate_stages(&self, catalog: &[Task], rules: &Execution) -> Result<()> {
        identifier("id", &self.id, 1)?;
        ensure!(
            !self.stages.is_empty() && !self.description.trim().is_empty(),
            Error::invalid_argument("a workflow needs a description and stages")
        );
        let mut names = BTreeSet::new();
        for (index, stage) in self.stages.iter().enumerate() {
            identifier("stage", &stage.name, 1)?;
            ensure!(
                names.insert(&stage.name),
                Error::invalid_argument(format!("duplicate stage {}", stage.name))
            );
            stage.validate_condition(&self.stages[..index], rules)?;
            stage
                .validate(catalog, rules)
                .with_context(|| format!("{} / {}", self.id, stage.name))?;
        }
        Ok(())
    }

    fn review(&self, through: &str) -> Result<&[Stage]> {
        self.stages
            .iter()
            .position(|stage| stage.name == through)
            .map(|end| &self.stages[..=end])
            .with_context(|| Error::failed_precondition(format!("review needs an {through} stage")))
    }

    fn plan(&self, catalog: &[Task], policy: &Constraints) -> Vec<Stage> {
        let stages = self.stages.iter();
        let read_only = |stage: &&Stage| stage.read_only(catalog);
        if policy.all_read_only {
            // The package report can cite source ranges without the annotation stage.
            stages.filter(read_only).cloned().collect()
        } else {
            stages.take_while(read_only).cloned().collect()
        }
    }

    fn check_review(&self, stages: &[Stage], catalog: &[Task], rules: &Execution) -> Result<()> {
        let report = rules.task(Role::Report)?;
        ensure!(
            stages.last().is_some_and(|s| s.tasks().last() == Some(report))
                && !stages.iter().any(|s| s.writes(catalog)),
            Error::invalid_argument(format!(
                "{} needs a read-only assessment ending with {report}",
                self.id
            ))
            .at("stages")
        );
        require_all(stages.iter(), rules.tasks(Role::Assess))
    }

    pub(crate) fn schedule(&self, catalog: &[Task], mode: &str, rules: &Execution) -> Result<Self> {
        let policy = rules.policy(&self.id);
        let stages = match (mode, policy.review_through.as_deref()) {
            ("full", _) => self.stages.clone(),
            ("review", Some(end)) => self.review(end)?.to_vec(),
            ("plan", _) => self.plan(catalog, policy),
            _ => {
                let allowed = rules.review_modes().join(", ");
                bail!(
                    Error::invalid_argument(format!("choose full, plan, or review for {allowed}"))
                        .at("mode")
                );
            }
        };
        ensure!(
            !stages.is_empty(),
            Error::failed_precondition("this workflow has no read-only planning stage")
        );
        Ok(Self { id: self.id.clone(), description: self.description.clone(), stages })
    }
}

/// The embedded blind groups define the independent design and the read-only work
/// they must finish before an override can request the checkout.
struct Design<'a> {
    rules: &'a Execution,
    template: &'a Workflow,
    catalog: &'a [Task],
    primary: Vec<&'a str>,
    reports: Vec<&'a str>,
}

impl<'a> Design<'a> {
    fn read(template: &'a Workflow, rules: &'a Execution, catalog: &'a [Task]) -> Result<Self> {
        let mut stages = template.stages.iter();
        let blind = stages
            .find(|s| s.groups.iter().any(|g| g.context == Context::Blind))
            .context("missing embedded blind design")?;
        let primary = blind
            .groups
            .iter()
            .find(|g| !g.tasks.iter().any(|t| rules.has(Role::Independent, t.id())))
            .context("missing primary design")?;
        let reports = stages.take_while(|s| s.report_group()).flat_map(Stage::tasks).collect();
        let primary = primary.tasks.iter().map(TaskRef::id).collect();
        Ok(Self { rules, template, catalog, primary, reports })
    }

    fn validate(&self, flow: &Workflow) -> Result<()> {
        self.after(&flow.stages)?;
        let policy = self.rules.policy(&flow.id);
        let steps = self.milestones(policy.sequence)?;
        let tasks: Vec<_> = flow.tasks().collect();
        self.check_order(&flow.id, &tasks, &steps)?;
        self.reviews(flow, policy.setup)?;
        for stage in &flow.stages {
            stage.validate_handoff(&flow.id, &steps)?;
        }
        Ok(())
    }

    fn reviews(&self, flow: &Workflow, setup: Option<SetupKind>) -> Result<()> {
        let read_only = |stage: &&Stage| !stage.writes(self.catalog);
        if setup != Some(SetupKind::Empty) {
            require_all(flow.stages.iter().take_while(read_only), self.rules.tasks(Role::Assess))?;
        }
        if flow.tasks().any(|id| self.rules.has(Role::Edit, id)) {
            require_all(
                flow.stages.iter().rev().take_while(read_only),
                self.rules.tasks(Role::Verify),
            )?;
        }
        Ok(())
    }

    fn check_order(&self, name: &str, tasks: &[&str], steps: &[&str]) -> Result<()> {
        let policy = self.rules.policy(name);
        match policy.sequence {
            Sequence::Baseline => self.require_baseline(tasks, steps),
            Sequence::Ordered => self.require_outputs(name, tasks, steps),
            _ if policy.setup.is_some() => require_setup(tasks, self.rules),
            _ => Ok(()),
        }
    }

    fn writes(&self, id: &str) -> bool {
        Task::find(self.catalog, id).is_ok_and(|task| task.approval() || task.writes())
    }

    fn milestones(&self, sequence: Sequence) -> Result<Vec<&'a str>> {
        let tasks = self.after(&self.template.stages)?.iter().flat_map(Stage::tasks);
        match sequence {
            Sequence::Baseline => {
                Ok(tasks.filter(|id| self.rules.has(Role::Baseline, id)).collect())
            }
            Sequence::Ordered => self.ordered(tasks),
            _ => Ok(Vec::new()),
        }
    }

    fn ordered(&self, tasks: impl Iterator<Item = &'a str>) -> Result<Vec<&'a str>> {
        let interview = self.rules.task(Role::Interview)?;
        let first = self.template.stages.first().filter(|s| s.tasks().eq([interview]));
        let steps: Vec<_> = first
            .into_iter()
            .flat_map(Stage::tasks)
            .chain(tasks.filter(|id| !self.rules.has(Role::Assess, id)))
            .collect();
        if steps.iter().any(|id| self.rules.has(Role::SaveGoal, id)) {
            require_order(steps.iter().copied(), self.goal_steps()?)?;
        }
        Ok(steps)
    }

    fn goal_steps(&self) -> Result<[&str; 3]> {
        Ok([
            self.rules.task(Role::DraftGoal)?,
            self.rules.task(Role::Consent)?,
            self.rules.task(Role::SaveGoal)?,
        ])
    }

    fn after<'s>(&self, stages: &'s [Stage]) -> Result<&'s [Stage]> {
        let brief = self.rules.task(Role::Brief)?;
        let independent = self.rules.task(Role::Independent)?;
        let interview = self.rules.task(Role::Interview)?;
        let mut stages = stages.iter();
        if stages.as_slice().first().is_some_and(|s| s.tasks().eq([interview])) {
            stages.next();
        }
        ensure!(
            stages.next().is_some_and(|s| s.publishes_brief(brief)),
            Error::invalid_argument(format!(
                "publish {brief}.brief before starting the blind groups"
            ))
            .at("stages")
        );
        ensure!(
            stages.next().is_some_and(|s| s.blind_pair(independent,&self.primary)),
            Error::invalid_argument("give independent design and the primary domain and concept design to two blind groups").at("stages")
        );
        let mut required = self.reports.iter().copied().peekable();
        while let Some(&next) = required.peek() {
            let valid = stages.next().is_some_and(|stage| {
                stage.report_group() && stage.tasks().all(|id| required.next() == Some(id))
            });
            if !valid {
                let message = format!("finish {next} in a report group before inspecting source");
                bail!(Error::invalid_argument(message).at("stages"));
            }
        }
        Ok(stages.as_slice())
    }

    // Extra read-only checks are fine, but additional changes or approvals are not.
    fn require_outputs(&self, name: &str, tasks: &[&str], steps: &[&str]) -> Result<()> {
        let actual = tasks.iter().copied().filter(|&id| steps.contains(&id) || self.writes(id));
        ensure!(
            actual.eq(steps.iter().copied()),
            Error::invalid_argument(format!(
                "{name} requires these tasks in order and no other edits: {}",
                steps.join(", ")
            ))
            .at("stages")
        );
        Ok(())
    }

    fn require_baseline(&self, tasks: &[&str], steps: &[&str]) -> Result<()> {
        let steps = steps.iter().copied();
        require_order(tasks.iter().copied(), steps.clone())?;
        let baseline = tasks.iter().copied().take_while(|task| !self.writes(task));
        require_order(baseline, steps.take_while(|&id| !self.rules.has(Role::Edit, id)))
    }
}

fn require_all<'a>(stages: impl Iterator<Item = &'a Stage>, required: &[String]) -> Result<()> {
    let tasks: Vec<_> = stages.flat_map(Stage::tasks).collect();
    for id in required {
        ensure!(
            tasks.contains(&id.as_str()),
            Error::invalid_argument(format!("missing or misplaced review {id}")).field(
                "stages",
                "finish assessment before edits and verify the combined result in a later stage"
            )
        );
    }
    Ok(())
}

fn require_setup(tasks: &[&str], rules: &Execution) -> Result<()> {
    let draft = rules.task(Role::DraftGoal)?;
    let consent = rules.task(Role::Consent)?;
    let mut remaining = tasks.iter().copied();
    require_order(&mut remaining, [draft, consent])?;
    ensure!(
        !remaining.clone().any(|id| id == draft),
        Error::invalid_argument(format!("the final {draft} must precede {consent}")).at("stages")
    );
    require_order(remaining, [rules.task(Role::SaveGoal)?, rules.task(Role::ApplyPolicy)?])
}

fn require_order<'a, 'b>(
    mut tasks: impl Iterator<Item = &'a str>,
    required: impl IntoIterator<Item = &'b str>,
) -> Result<()> {
    for id in required {
        ensure!(
            tasks.any(|task| task == id),
            Error::invalid_argument(format!("missing or misplaced design review {id}")).field(
                "stages",
                "assess existing owners before edits and verify boundaries after edits"
            )
        );
    }
    Ok(())
}
