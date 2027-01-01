//! A group can deliver structured results or named project resources. Only Git can supply changes.
mod approval;
mod checks;
mod citations;
mod graph;
mod packages;
mod resources;

pub(crate) use checks::UNAVAILABLE;
pub(crate) use resources::apply;

use crate::{
    Artifact, Assignment, Check, Group, Kind, Output, Project, Run, StageState, Task,
    brief::Inputs,
    catalog::execution,
    cleanup::CheckoutLease,
    embedded::{Role, SetupKind},
    run::{Evidence, Frozen},
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use serde_json::{Value, json};
use snapshots::Repository;
use spec::{Lock, Spec, Stored as _};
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

    pub(crate) fn prepare<'b>(
        &'b self,
        task: &Task,
        outputs: &'b BTreeMap<String, Value>,
        omitted: &BTreeMap<String, String>,
    ) -> Result<Delivery<'b>> {
        let mut work = Delivery::new(self, outputs)?;
        for (name, output) in &task.outputs {
            if !omitted.contains_key(name) {
                work.record(name, output)?;
            }
        }
        work.authorize(task)?;
        Ok(work)
    }

    pub(crate) fn verify_value(
        &self,
        name: &str,
        output: &Output,
        value: &Value,
        declared: &mut BTreeSet<String>,
    ) -> Result<&'static str> {
        match output.kind {
            Kind::Data => {
                output.validate_value(name, value)?;
                if output.verify.contains(&Check::Documents) {
                    let baseline = &self.stage.baseline;
                    let reviewed =
                        resources::documents(self.dir()?, self.frozen, &self.git, baseline, value)?;
                    declared.extend(reviewed);
                }
                if let Some(check) = output.graph_check() {
                    let paths = graph_paths(self, name, value)?;
                    if check == Check::Knowledge {
                        declared.extend(paths);
                    }
                }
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
        let proposal_task = execution()?.task(Role::ProposePolicy)?;
        let snapshot = &evidence.snapshot;
        // A direct proposal advances the stage before its outputs are persisted.
        let proposal = if self.item.pending()?.task == proposal_task {
            evidence.artifacts.iter().find(|output| output.name == approval::POLICY_OUTPUT)
        } else {
            self.run.latest_output(proposal_task, approval::POLICY_OUTPUT)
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
        let rules = execution()?;
        if rules.has(Role::SaveGoal, id) {
            return self.review()?.goal(outputs);
        }
        if rules.has(Role::ApplyPolicy, id) {
            return self.review()?.policy();
        }
        if rules.policy(&self.run.header.name).package_evidence {
            packages::check(id, outputs, || self.review())?;
        }
        Ok(BTreeSet::new())
    }

    fn review(&self) -> Result<approval::Review<'_>> {
        Ok(approval::Review {
            project: self.project,
            run: self.run,
            frozen: self.frozen,
            dir: self.dir()?,
        })
    }

    pub(crate) fn verify_changes(&self, changed: &[String]) -> Result<()> {
        if changed.is_empty() {
            return Ok(());
        }
        ensure!(
            !changed.iter().any(|path| store::local::is_internal(Path::new(path))),
            Error::failed_precondition("private runtime data cannot be published")
        );
        let dir = self.dir()?;
        for path in changed {
            resources::verify_definition(dir, path)?;
        }
        if changed.iter().any(|p| p == ".stopslop/.gitignore") {
            let path = dir.join(".stopslop/.gitignore");
            ensure!(
                path.symlink_metadata()?.is_file()
                    && store::local::protects_runtime(&std::fs::read_to_string(path)?),
                Error::failed_precondition("keep /local/ ignored in .stopslop/.gitignore")
            );
        }
        Ok(())
    }

    pub(crate) fn checks(&self, snapshot: &str, checks: &BTreeSet<Check>) -> Result<Vec<Value>> {
        let mut passed = Vec::new();
        for &check in checks {
            let report = match check {
                Check::Architecture => checks::architecture(self.dir()?)?,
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

/// Evidence for one task, bounded by the previous accepted snapshot in this group.
pub(crate) struct Delivery<'a> {
    attempt: &'a Attempt<'a>,
    values: &'a BTreeMap<String, Value>,
    group: &'a Group,
    pub(crate) result: Evidence,
    declared: BTreeSet<String>,
    changed: Vec<String>,
    pub(crate) queued: BTreeSet<Check>,
    passed: Vec<Value>,
}

impl<'a> Delivery<'a> {
    fn new(attempt: &'a Attempt<'a>, values: &'a BTreeMap<String, Value>) -> Result<Self> {
        let result = attempt.propose()?;
        let changed = attempt.git.changes(attempt.prior(), &result.snapshot)?.changed()?;
        Ok(Self {
            group: attempt.item.definition(attempt.stage, attempt.frozen)?,
            attempt,
            values,
            result,
            changed,
            declared: BTreeSet::new(),
            queued: BTreeSet::new(),
            passed: Vec::new(),
        })
    }

    fn record(&mut self, name: &str, output: &Output) -> Result<()> {
        let a = self.attempt;
        let artifact = if output.kind == Kind::Patch {
            ensure!(
                !self.changed.is_empty(),
                Error::failed_precondition(format!("expected changes for {name}"))
            );
            Artifact::patch(&a.git, name, a.prior(), &self.result.snapshot)?
        } else {
            let value = &self.values[name];
            let kind = a.verify_value(name, output, value, &mut self.declared)?;
            Artifact::store_json(&a.project.root, name, kind, value)?
        };
        self.result.artifacts.push(artifact);
        self.schedule(name, &output.verify)
    }

    fn schedule(&mut self, name: &str, checks: &[Check]) -> Result<()> {
        let a = self.attempt;
        for &check in checks {
            if check.path_field().is_some() {
                let files = a.git.files(&a.stage.baseline)?;
                let input = &self.values[name];
                self.passed.push(checks::coverage(files, self.group, check, input)?);
            } else {
                self.queued.insert(check);
            }
        }
        Ok(())
    }

    fn authorize(&mut self, task: &Task) -> Result<()> {
        let patch = self.result.artifacts.iter().any(|a| a.kind == "patch");
        let owner = self.attempt.verify_task(&task.id, self.values)?;
        let policy = execution()?.has(Role::ApplyPolicy, &task.id);
        ensure!(
            !policy || patch != self.changed.is_empty(),
            Error::failed_precondition("submit changes to the policy and lock as a patch")
        );
        for path in &self.changed {
            let protected = matches!(path.as_str(), Spec::FILE | Lock::FILE)
                || path == &store::docs::path("goal");
            ensure!(
                !(policy || protected) || owner.contains(path),
                Error::failed_precondition(format!("no owner approval for {path} in {}", task.id))
            );
        }
        self.declared.extend(owner);
        self.verify_paths(patch)?;
        self.attempt.verify_changes(&self.changed)
    }

    fn verify_paths(&self, patch: bool) -> Result<()> {
        let group = self.group;
        let in_scope = group.matcher()?;
        for path in &self.changed {
            ensure!(
                in_scope(path),
                Error::failed_precondition(format!(
                    "{path} is outside the scope of {}",
                    group.name
                ))
            );
            let design = [knowledge::FOLDER, knowledge::ONTOLOGIES, knowledge::FLOWS]
                .iter()
                .any(|folder| Path::new(path).starts_with(folder));
            ensure!(
                self.declared.contains(path) || (patch && !design),
                Error::failed_precondition(format!(
                    "undeclared change to {path}. Submit the corresponding output or revert it"
                ))
            );
        }
        Ok(())
    }

    pub(crate) fn finish(
        mut self,
        task: &Task,
        omitted: &BTreeMap<String, String>,
    ) -> Result<Evidence> {
        if execution()?.has(Role::Compliance, &task.id) && self.queued.remove(&Check::Architecture)
        {
            let report = self.values.get("enforcement").context("missing enforcement report")?;
            let a = self.attempt;
            let existing =
                execution()?.policy(&a.run.header.name).setup == Some(SetupKind::Existing);
            let edits = a.git.changes(&a.run.baseline, &self.result.snapshot)?.changed()?;
            self.passed.push(checks::compliance(a.dir()?, report, existing.then_some(&edits))?);
        }
        self.passed.extend(self.attempt.checks(&self.result.snapshot, &self.queued)?);
        if self.result.proposal.is_none()
            && let Some(dir) = &self.attempt.item.worktree
        {
            self.attempt.git.worktree(Path::new(dir)).verify(&self.result.snapshot)?;
        }
        self.result.verification =
            json!({"omitted":omitted,"checks":self.passed,"files_changed":self.changed.len()});
        Ok(self.result)
    }
}
