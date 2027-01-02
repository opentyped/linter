//! Validate one submission before recording its immutable artifacts.
use super::{Attempt, checks};
use crate::{Artifact, Check, Group, Kind, Output, Task, run::Evidence};
use anyhow::{Result, ensure};
use error::Error;
use serde_json::{Value, json};
use spec::{Lock, Spec, Stored as _};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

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
    pub(crate) fn prepare(
        attempt: &'a Attempt<'a>,
        task: &Task,
        outputs: &'a BTreeMap<String, Value>,
        omitted: &BTreeMap<String, String>,
    ) -> Result<Self> {
        let mut work = Self::new(attempt, outputs)?;
        for (name, output) in &task.outputs {
            if !omitted.contains_key(name) {
                work.record(name, output)?;
            }
        }
        work.authorize(task)?;
        Ok(work)
    }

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
            self.patch(name)?
        } else {
            let value = &self.values[name];
            let kind = a.verify_value(name, output, value, &mut self.declared)?;
            Artifact::store_json(&a.project.root, name, kind, value)?
        };
        self.result.artifacts.push(artifact);
        self.schedule(name, &output.verify)
    }

    fn patch(&self, name: &str) -> Result<Artifact> {
        let a = self.attempt;
        ensure!(
            !self.changed.is_empty(),
            Error::failed_precondition(format!("expected changes for {name}"))
        );
        Artifact::patch(&a.git, name, a.prior(), &self.result.snapshot)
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
        let policy =
            crate::Library::released()?.declares(&task.id, crate::task::POLICY_OUTPUT, Kind::Patch);
        ensure!(
            !policy || patch != self.changed.is_empty(),
            Error::failed_precondition("submit changes to the policy and lock as a patch")
        );
        self.check_owner(task, &owner, policy)?;
        self.declared.extend(owner);
        self.verify_paths(patch)?;
        self.attempt.verify_changes(&self.changed)
    }

    fn check_owner(&self, task: &Task, owner: &BTreeSet<String>, policy: bool) -> Result<()> {
        for path in &self.changed {
            let protected = matches!(path.as_str(), Spec::FILE | Lock::FILE)
                || path == &store::docs::path("goal");
            ensure!(
                !(policy || protected) || owner.contains(path),
                Error::failed_precondition(format!("no owner approval for {path} in {}", task.id))
            );
        }
        Ok(())
    }

    fn verify_paths(&self, patch: bool) -> Result<()> {
        let group = &self.group.name;
        let in_scope = self.group.matcher()?;
        for path in &self.changed {
            ensure!(
                in_scope(path),
                Error::failed_precondition(format!("{path} is outside the scope of {group}"))
            );
            if !self.declared.contains(path) && (!patch || Self::design_file(path)) {
                return Err(Error::failed_precondition(format!(
                    "undeclared change to {path}. Submit the corresponding output or revert it"
                ))
                .into());
            }
        }
        Ok(())
    }

    // A code patch alone cannot authorize an edit to a knowledge artifact.
    fn design_file(path: &str) -> bool {
        [knowledge::FOLDER, knowledge::ONTOLOGIES, knowledge::FLOWS]
            .iter()
            .any(|folder| Path::new(path).starts_with(folder))
    }

    // Only the original structured report asks the agent to reproduce the baseline.
    fn legacy_report(&self, task: &Task) -> Option<&'a Value> {
        let out = task.outputs.get("enforcement")?;
        let schema = out.schema.as_ref()?;
        let legacy = schema.pointer("/properties/baseline/items").is_some()
            && schema.pointer("/properties/violations").is_some()
            && schema.pointer("/properties/skipped").is_some();
        if legacy && out.verify.contains(&Check::Architecture) {
            self.values.get("enforcement")
        } else {
            None
        }
    }

    fn run_checks(&mut self, task: &Task) -> Result<()> {
        let legacy = self.legacy_report(task);
        self.passed.extend(self.attempt.checks(&self.result.snapshot, &self.queued, legacy)?);
        Ok(())
    }

    pub(crate) fn finish(
        mut self,
        task: &Task,
        omitted: &BTreeMap<String, String>,
    ) -> Result<Evidence> {
        self.run_checks(task)?;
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
