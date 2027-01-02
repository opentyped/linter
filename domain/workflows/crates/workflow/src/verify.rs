//! A group can deliver structured results or named project resources. Only Git can supply changes.
mod approval;
mod checks;
mod citations;
pub(crate) mod delivery;
mod graph;
mod packages;
mod resources;

pub(crate) use checks::UNAVAILABLE;
pub(crate) use resources::apply;

use crate::{
    Assignment, Check, Kind, Output, Project, Run, Setup, StageState,
    cleanup::CheckoutLease,
    inputs::Inputs,
    run::{Evidence, Frozen},
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use serde_json::{Value, json};
use snapshots::Repository;
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// A single task's delta starts at the last accepted checkpoint in this group.
pub(crate) struct Attempt<'a> {
    pub project: &'a Project,
    pub run: &'a Run,
    pub frozen: &'a Frozen,
    pub stage: &'a StageState,
    pub item: &'a Assignment,
    pub git: Repository,
}

impl<'a> Attempt<'a> {
    pub(crate) fn new(
        project: &'a Project,
        run: &'a Run,
        frozen: &'a Frozen,
        id: &str,
    ) -> Result<Self> {
        let stage = run.current()?;
        let item = stage.assignment(id)?;
        ensure!(
            run.header.status == "active",
            Error::failed_precondition("run is no longer active")
        );
        Ok(Self { project, run, frozen, stage, item, git: project.git()? })
    }

    // Writers can build and test in parallel. Only publication takes the project lock.
    pub(crate) fn exclusive(&self) -> Result<Option<CheckoutLease>> {
        if !self.item.needs_private_checkout(self.stage, self.frozen)? {
            return Ok(None);
        }
        let dir = self.dir()?;
        self.git.worktree(dir).check_owner()?;
        CheckoutLease::acquire(dir).map(Some)
    }

    pub(crate) fn dir(&self) -> Result<&Path> {
        self.item
            .worktree
            .as_deref()
            .map(Path::new)
            .context(Error::failed_precondition("this check needs a project checkout"))
    }

    pub(crate) fn prior(&self) -> &str {
        self.item.checkpoint.snapshot.as_deref().unwrap_or(&self.stage.baseline)
    }

    pub(crate) fn propose(&self) -> Result<Evidence> {
        let proposal = if self.item.needs_private_checkout(self.stage, self.frozen)? {
            let label = format!("task/{}/{}", self.item.id, store::resources::random_id()?);
            Some(self.git.worktree(self.dir()?).propose(&self.run.header.id.to_string(), &label)?)
        } else {
            if let Some(dir) = self.item.worktree.as_deref() {
                self.git.worktree(Path::new(dir)).verify(self.prior())?;
            }
            None
        };
        let snapshot =
            proposal.as_ref().map_or_else(|| self.prior().to_owned(), |p| p.id().to_owned());
        Ok(Evidence { snapshot, proposal, artifacts: vec![], verification: Value::Null })
    }

    pub(crate) fn verify_value(
        &self,
        name: &str,
        output: &Output,
        value: &Value,
        declared: &mut BTreeSet<String>,
    ) -> Result<&'static str> {
        match output.kind {
            Kind::Text | Kind::Data => {
                output.validate_value(name, value)?;
                if output.kind == Kind::Text {
                    return Ok("text");
                }
                declared.extend(self.verify_proof(name, output, value)?);
                Ok("data")
            }
            Kind::Document => {
                declared.insert(resources::document(self.dir()?, self.frozen, output, value)?);
                Ok("document")
            }
            Kind::Annotations => {
                let paths = self.git.files(&self.stage.baseline)?.into_iter().collect();
                declared.extend(resources::annotations(self.dir()?, self.run, value, &paths)?);
                Ok("annotations")
            }
            Kind::Patch => {
                Err(Error::invalid_argument("the runner captures patches directly").into())
            }
        }
    }

    pub(crate) fn policy_unchanged(&self, evidence: &Evidence) -> Result<bool> {
        let current = &self.item.pending()?.task;
        let snapshot = &evidence.snapshot;
        // A direct proposal advances the stage before its outputs are persisted.
        let proposal = if crate::Library::released()?.declares(
            current,
            crate::task::POLICY_OUTPUT,
            Kind::Data,
        ) {
            evidence.artifacts.iter().find(|output| output.name == crate::task::POLICY_OUTPUT)
        } else {
            self.run.evidence(crate::task::POLICY_OUTPUT, Kind::Data)?
        }
        .context(Error::failed_precondition(
            "a policy decision needs the proposed specification",
        ))?;
        let data = proposal.read_json(&self.project.root)?;
        approval::Policy::unchanged(&self.git, snapshot, &data)
    }

    /// Return the approved project paths for this submission. Other tasks authorize no paths.
    /// A failed check leaves publication and retry history to the caller.
    pub(crate) fn verify_task(
        &self,
        id: &str,
        outputs: &BTreeMap<String, Value>,
    ) -> Result<BTreeSet<String>> {
        let Self { project, run, frozen, .. } = self;
        let review = || self.dir().map(|dir| approval::Review { project, run, frozen, dir });
        if self.frozen.package_review()? {
            packages::check(id, outputs, review)?;
        }
        match crate::Library::released()?.0.iter().find(|task| task.id == id) {
            Some(task) if task.writes() => review()?.paths(task, outputs),
            _ => Ok(BTreeSet::new()),
        }
    }

    fn verify_proof(&self, name: &str, output: &Output, value: &Value) -> Result<BTreeSet<String>> {
        let mut declared = BTreeSet::new();
        if output.verify.contains(&Check::Documents) {
            let baseline = &self.stage.baseline;
            let documents =
                resources::documents(self.dir()?, self.frozen, &self.git, baseline, value)?;
            declared.extend(documents);
        }
        if let Some(check) = output.graph_check() {
            let paths = graph_paths(self, name, value)?;
            if check == Check::Knowledge {
                declared.extend(paths);
            }
        }
        Ok(declared)
    }

    pub(crate) fn verify_changes(&self, changed: &[String]) -> Result<()> {
        for path in changed {
            resources::verify_change(self.dir()?, path)?;
        }
        Ok(())
    }

    fn architecture(&self, snapshot: &str, legacy: Option<&Value>) -> Result<Value> {
        let changed = if self.run.header.name == Setup::workflows()?[1] {
            Some(self.git.changes(&self.run.baseline, snapshot)?.changed()?)
        } else {
            None
        };
        checks::architecture(self.dir()?, changed.as_deref(), legacy)
    }

    pub(crate) fn checks(
        &self,
        snapshot: &str,
        checks: &BTreeSet<Check>,
        legacy: Option<&Value>,
    ) -> Result<Vec<Value>> {
        let mut passed = Vec::new();
        for &check in checks {
            let report = match check {
                Check::Architecture => self.architecture(snapshot, legacy)?,
                Check::Tests | Check::Build => {
                    checks::Program::load(check)?.run(&self.project.root, snapshot)?
                }
                Check::Review if self.stage.direct() => continue,
                Check::Review => json!({"check":"review","required":crate::stage::COORDINATOR}),
                _ if check.path_field().is_some() => continue,
                _ => json!({"check":check}),
            };
            passed.push(report);
        }
        Ok(passed)
    }
}

fn graph_paths(attempt: &Attempt<'_>, output: &str, value: &Value) -> Result<BTreeSet<String>> {
    let dir = attempt.dir()?;
    let mut proof = Cow::Borrowed(value);
    let workflow = &attempt.run.header.name;
    if let Some(report) = graph::Report::find(workflow, &attempt.stage.name, output)? {
        graph::model(&attempt.project.root, attempt.run, dir, value)?;
        if let Some(source) = report.input {
            inherit(attempt, source, &mut proof)?;
        }
    }
    graph::verify(dir, &proof)
}

fn inherit(
    attempt: &Attempt<'_>,
    (key, field): (String, &str),
    proof: &mut Cow<'_, Value>,
) -> Result<()> {
    // A read-only review can separate two edits. Resolve only the declared proof
    // under the same publication and visibility rules as an explicit lookup.
    let inputs = Inputs::available(attempt.run, attempt.frozen, attempt.stage, attempt.item)?;
    let Some(input) = inputs.artifacts.get(&key) else {
        // A project override may omit this handoff.
        return Ok(());
    };
    let mut report = input.read_json(&attempt.project.root)?;
    graph::verify_baseline(&attempt.git, &attempt.stage.baseline, proof, &report)?;
    if let Some(evidence) = report.get_mut(field) {
        proof.to_mut()[field] = evidence.take();
    }
    Ok(())
}
