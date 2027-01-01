//! Recheck the owner's published proposals against the checkout, including unchanged files.
use super::resources::current;
use crate::{Artifact, Project, Run, brief, catalog::execution, embedded::Role, run::Frozen};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use serde_json::Value;
use snapshots::Repository;
use spec::{Lock, Spec, Stored as _};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(super) const POLICY_OUTPUT: &str = "specification";

pub(super) struct Review<'a> {
    pub project: &'a Project,
    pub run: &'a Run,
    pub frozen: &'a Frozen,
    pub dir: &'a Path,
}

impl Review<'_> {
    fn approved(&self, proposals: &[&Artifact]) -> Result<()> {
        let (stage, (owner, consent)) = self
            .run
            .stages
            .iter()
            .rev()
            .find_map(|stage| Some((stage, stage.owner_consent()?)))
            .context(Error::failed_precondition("missing owner approval for this proposal"))?;
        let inputs = brief::Inputs::collect(self.run, self.frozen, stage, owner)?;
        let saved = consent.read_json(&self.project.root)?;
        ensure!(
            saved["digest"] == inputs.digest(self.run, stage, owner),
            Error::failed_precondition("consent does not match the owner's approval brief")
        );
        for proposal in proposals {
            ensure!(
                inputs
                    .artifacts
                    .values()
                    .any(|a| a.id == proposal.id && a.object == proposal.object),
                Error::failed_precondition(format!(
                    "publish {} before owner approval",
                    proposal.name
                ))
            );
        }
        Ok(())
    }

    /// Match each saved document once, in submission order, and return its project path.
    /// The first bad row rejects the entire submission.
    pub(super) fn goal(&self, outputs: &BTreeMap<String, Value>) -> Result<BTreeSet<String>> {
        let Self { run, project, .. } = *self;
        let draft = execution()?.task(Role::DraftGoal)?;
        let proposal = run
            .latest_output(draft, "goal")
            .context(Error::failed_precondition("missing proposed Goal"))?;
        let drafts = run
            .latest_output(draft, "drafts")
            .context(Error::failed_precondition("missing proposed use cases"))?;
        self.approved(&[proposal, drafts])?;
        ensure!(
            outputs.get("goal").is_some_and(|id| id == "goal"),
            Error::failed_precondition("submit the approved document under the ID goal")
        );
        let revisions =
            outputs.get("revisions").context(Error::invalid_argument("missing revisions"))?;
        self.check_goal(proposal, revisions)?;
        let drafts = drafts.read_json(&project.root)?;
        let mut paths = self.cases(array(&drafts, "cases")?, array(revisions, "cases")?)?;
        paths.insert(store::docs::path("goal"));
        Ok(paths)
    }

    fn check_goal(&self, proposal: &Artifact, revisions: &Value) -> Result<()> {
        let saved = current(self.dir, self.frozen, "goal", Some("goal"))?;
        ensure!(
            saved["body"] == proposal.read_json(&self.project.root)?["text"]
                && saved["revision"] == revisions["revision"],
            Error::failed_precondition("check the approved Goal text and saved goal revision")
        );
        let mut evidence = array(&saved, "files")?.iter().chain(array(&saved, "folders")?);
        let reported = array(revisions, "evidence")?;
        ensure!(
            evidence.clone().count() == reported.len() && evidence.all(|v| reported.contains(v)),
            Error::failed_precondition("report the saved goal's linked files and folders")
        );
        Ok(())
    }

    fn cases(&self, drafts: &[Value], revisions: &[Value]) -> Result<BTreeSet<String>> {
        let mut expected = use_cases(drafts)?;
        let mut paths = BTreeSet::new();
        for row in revisions {
            paths.insert(self.check_case(row, &mut expected)?);
        }
        if let Some(id) = expected.keys().next() {
            error::bail!(FailedPrecondition, "missing approved use case {id}");
        }
        Ok(paths)
    }

    fn check_case(&self, row: &Value, expected: &mut BTreeMap<&str, String>) -> Result<String> {
        let id = field(row, "id")?;
        let Some(body) = expected.remove(id) else {
            error::bail!(FailedPrecondition, "unapproved or duplicate use case {id}");
        };
        let saved = current(self.dir, self.frozen, id, Some("use-case"))?;
        error::ensure!(
            saved["body"] == body && saved["revision"] == row["revision"],
            FailedPrecondition,
            "check the full approved text and revision of {id}"
        );
        Ok(store::docs::path(id))
    }

    /// Return the changed policy paths after checking the proposal and its approval.
    pub(super) fn policy(&self) -> Result<BTreeSet<String>> {
        let policy = Policy::read(self.dir)?;
        let changes = policy.changes(self)?;
        let proposal =
            self.run.latest_output(execution()?.task(Role::ProposePolicy)?, POLICY_OUTPUT);
        if changes.is_empty()
            && proposal.is_none()
            && execution()?.policy(&self.run.header.name).allow_unchanged_policy
        {
            return Ok(changes);
        }
        let proposal = proposal.context(Error::failed_precondition("missing proposed policy"))?;
        policy.matches(&proposal.read_json(&self.project.root)?, &changes)?;
        if !changes.is_empty() || !skipped(self.run, proposal) {
            self.approved(&[proposal])?;
        }
        Ok(changes)
    }
}

fn array<'a>(value: &'a Value, key: &str) -> Result<&'a [Value]> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .with_context(|| Error::invalid_argument(format!("missing {key} array")))
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .with_context(|| Error::invalid_argument(format!("missing {key}")))
}

fn case_body(draft: &Value) -> Result<String> {
    let title = field(draft, "title")?;
    let what = field(draft, "what")?;
    let how = field(draft, "how")?;
    let why = field(draft, "why")?;
    Ok(format!("# {title}\n\n## What\n{what}\n\n## How\n{how}\n\n## Why\n{why}\n"))
}

fn use_cases(drafts: &[Value]) -> Result<BTreeMap<&str, String>> {
    let mut expected = BTreeMap::new();
    for draft in drafts {
        let id = field(draft, "id")?;
        ensure!(
            id != "goal" && expected.insert(id, case_body(draft)?).is_none(),
            Error::failed_precondition(format!("use a distinct use-case ID for {id}"))
        );
    }
    Ok(expected)
}

fn saved_text(dir: &Path, path: &str) -> Result<String> {
    let required = || Error::failed_precondition(format!("expected a regular file at {path}"));
    let bytes = source::read_source(dir, path).with_context(required)?.with_context(required)?;
    String::from_utf8(bytes)
        .with_context(|| Error::failed_precondition(format!("invalid text at {path}")))
}

// A conditional approval belongs only to the proposal in the immediately preceding stage.
fn skipped(run: &Run, proposal: &Artifact) -> bool {
    run.stages.windows(2).any(|pair| {
        pair[1].status == "unchanged"
            && pair[0]
                .assignments
                .iter()
                .flat_map(|group| &group.tasks)
                .filter_map(|task| task.attempts.last())
                .flat_map(|attempt| &attempt.outputs)
                .any(|output| output.id == proposal.id)
    })
}

pub(super) struct Policy {
    text: String,
    pins: String,
    lock: Lock,
}

impl Policy {
    fn read(dir: &Path) -> Result<Self> {
        let text = saved_text(dir, Spec::FILE)?;
        let pins = saved_text(dir, Lock::FILE)?;
        let lock = pins.parse().context(Error::failed_precondition("invalid policy lock"))?;
        arch::pinned(&text, &lock)?;
        Ok(Self { text, pins, lock })
    }

    pub(super) fn unchanged(git: &Repository, snapshot: &str, proposal: &Value) -> Result<bool> {
        let Some(text) = proposal["text"].as_str() else { return Ok(false) };
        let changes = Self::diff(git, snapshot, text, proposal["lock"].as_str())?;
        Ok(changes.is_empty())
    }

    fn changes(&self, review: &Review<'_>) -> Result<BTreeSet<String>> {
        let base = &review.run.current()?.baseline;
        Self::diff(&review.project.git()?, base, &self.text, Some(&self.pins))
    }

    fn diff(
        git: &Repository,
        base: &str,
        text: &str,
        pins: Option<&str>,
    ) -> Result<BTreeSet<String>> {
        let files = git.files(base)?;
        let mut paths = BTreeSet::new();
        // Both files must exist, even if the proposal leaves the current pins in place.
        for (path, body) in [(Spec::FILE, Some(text)), (Lock::FILE, pins)] {
            if !files.iter().any(|p| p == path) {
                paths.insert(path.to_owned());
            } else if let Some(expected) = body
                && git.file(base, path)? != expected.as_bytes()
            {
                paths.insert(path.to_owned());
            }
        }
        Ok(paths)
    }

    fn matches(&self, proposal: &Value, changed: &BTreeSet<String>) -> Result<()> {
        ensure!(
            proposal["text"] == self.text,
            Error::failed_precondition("stopslop.spec must match the complete proposed text")
        );
        if let Some(expected) = proposal.get("lock") {
            ensure!(
                expected == &self.pins,
                Error::failed_precondition("stopslop.lock differs from the proposal")
            );
        } else if !changed.is_empty() {
            self.require_empty_lock(changed)?;
        }
        Ok(())
    }

    fn require_empty_lock(&self, changed: &BTreeSet<String>) -> Result<()> {
        ensure!(
            changed.contains(Spec::FILE)
                && self.lock.digests().iter().next().is_none()
                && self.pins == self.lock.to_string(),
            Error::failed_precondition("include the exact lock in the proposal for owner review")
        );
        Ok(())
    }
}
