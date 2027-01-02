//! Recheck required outputs against the snapshot that would reach the next stage.
use crate::{
    Artifact, Assignment, Check, Consolidation, Kind, Task, run::Evidence, verify::Attempt,
};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) struct Integration<'a> {
    attempt: &'a Attempt<'a>,
    head: &'a str,
    changed: BTreeSet<String>,
}

impl<'a> Integration<'a> {
    pub(crate) fn new(attempt: &'a Attempt<'a>, head: &'a str) -> Result<Self> {
        let base = &attempt.stage.baseline;
        let changed =
            if head == base { Vec::new() } else { attempt.git.changes(base, head)?.changed()? };
        if attempt.item.coordinator() {
            attempt.verify_changes(&changed)?;
        }
        Ok(Self { attempt, head, changed: changed.into_iter().collect() })
    }

    pub(crate) fn check_writer(
        attempt: &'a Attempt<'a>,
        task: &Task,
        evidence: &'a Evidence,
        checks: &mut BTreeSet<Check>,
    ) -> Result<()> {
        let position = attempt.item.pending()?.position;
        if position == 1 || evidence.proposal.is_none() {
            return Ok(());
        }
        let candidate = Self::new(attempt, &evidence.snapshot)?;
        candidate.previous(candidate.last_writer(task, position), checks)?;
        candidate.check_patch(task, &evidence.artifacts)
    }

    fn last_writer(&self, task: &Task, position: usize) -> bool {
        let attempt = self.attempt;
        // Reject broken earlier work while this writer can still fix it. Later
        // read-only tasks cannot repair the checkpoint they will publish.
        task.writes()
            && attempt.stage.direct()
            && !attempt.item.tasks[position..].iter().any(|next| {
                Task::find(&attempt.frozen.catalog.tasks, &next.task).is_ok_and(Task::writes)
            })
    }

    fn previous(&self, last_writer: bool, checks: &mut BTreeSet<Check>) -> Result<()> {
        let attempt = self.attempt;
        for occurrence in &attempt.item.tasks {
            let Some(result) = occurrence.accepted() else { continue };
            let original = Task::find(&attempt.frozen.catalog.tasks, &occurrence.task)?;
            self.check_patch(original, &result.outputs)?;
            if last_writer {
                self.recheck_outputs(original, &result.outputs, checks)?;
            }
        }
        Ok(())
    }

    pub(crate) fn patch(&self) -> Result<Option<Artifact>> {
        if self.changed.is_empty() {
            return Ok(None);
        }
        let base = &self.attempt.stage.baseline;
        Ok(Some(Artifact::patch(&self.attempt.git, "patch", base, self.head)?))
    }

    pub(crate) fn recheck(&self) -> Result<BTreeSet<Check>> {
        let stage = self.attempt.stage;
        // A baseline-only stage has no checkout for resource checks or merges.
        if self.attempt.item.worktree.is_none() {
            for group in stage.contributions() {
                self.check_patches(group)?;
            }
            return Ok(BTreeSet::new());
        }
        ensure!(
            stage.consolidation == Consolidation::Compare
                || self.attempt.item.checkpoint.integrated + 1 == stage.assignments.len(),
            Error::failed_precondition("resume the coordinator to integrate remaining groups")
        );
        self.recheck_checkout()
    }

    fn recheck_checkout(&self) -> Result<BTreeSet<Check>> {
        let mut allowed = BTreeSet::new();
        let mut checks = BTreeSet::new();
        for group in self.attempt.stage.contributions() {
            allowed.extend(self.group(group, &mut checks)?);
        }
        if let Some(path) = self.changed.difference(&allowed).next() {
            return Err(Error::failed_precondition(format!(
                "coordinator changed unrelated file {path}"
            ))
            .into());
        }
        Ok(checks)
    }

    fn group(&self, group: &Assignment, checks: &mut BTreeSet<Check>) -> Result<Vec<String>> {
        let attempt = self.attempt;
        let snapshot =
            group.checkpoint.snapshot.as_deref().context("missing verified group result")?;
        let paths = attempt.git.changes(&attempt.stage.baseline, snapshot)?.changed()?;
        for task in &group.tasks {
            let original = Task::find(&attempt.frozen.catalog.tasks, &task.task)?;
            let result = task.accepted().context("missing accepted contribution")?;
            self.check_patch(original, &result.outputs)?;
            self.recheck_outputs(original, &result.outputs, checks)?;
        }
        Ok(paths)
    }

    fn recheck_outputs(
        &self,
        task: &Task,
        artifacts: &[Artifact],
        checks: &mut BTreeSet<Check>,
    ) -> Result<()> {
        let defaults = crate::Library::released()?;
        let policy = defaults.declares(&task.id, "goal", Kind::Document)
            || defaults.declares(&task.id, "guidance", Kind::Document)
            || defaults.declares(&task.id, crate::task::POLICY_OUTPUT, Kind::Patch);
        let annotations = self.attempt.frozen.package_review()?
            && defaults.declares(&task.id, "notes", Kind::Annotations);
        let mut values = BTreeMap::new();
        for artifact in artifacts {
            let output = task.outputs.get(&artifact.name).context("unknown group output")?;
            checks.extend(
                output
                    .verify
                    .iter()
                    .filter(|c| matches!(c, Check::Architecture | Check::Build | Check::Tests)),
            );
            if output.kind != Kind::Patch && (policy || annotations || output.writes()) {
                let value = artifact.read_json(&self.attempt.project.root)?;
                self.attempt.verify_value(&artifact.name, output, &value, &mut BTreeSet::new())?;
                values.insert(artifact.name.clone(), value);
            }
        }
        if policy || annotations {
            self.attempt.verify_task(&task.id, &values)?;
        }
        Ok(())
    }

    // Check each occurrence separately. An unrelated edit cannot replace an earlier patch.
    fn check_patches(&self, group: &Assignment) -> Result<()> {
        for occurrence in &group.tasks {
            let Some(result) = occurrence.accepted() else { continue };
            let task = Task::find(&self.attempt.frozen.catalog.tasks, &occurrence.task)?;
            self.check_patch(task, &result.outputs)?;
        }
        Ok(())
    }

    fn check_patch(&self, task: &Task, artifacts: &[Artifact]) -> Result<()> {
        let Some((name, _)) =
            task.outputs.iter().find(|(_, output)| output.kind == Kind::Patch && !output.optional)
        else {
            return Ok(());
        };
        let artifact =
            artifacts.iter().find(|a| &a.name == name).context("missing required patch")?;
        let (base, head) = artifact.object.split_once("..").context("missing Git patch")?;
        let patch = self.attempt.git.changes(base, head)?;
        if let Some(path) = patch.missing_from(self.head)? {
            return Err(Error::failed_precondition(format!(
                "the snapshot drops the required patch {}.{name} in {}",
                task.id,
                path.display()
            ))
            .into());
        }
        Ok(())
    }
}
