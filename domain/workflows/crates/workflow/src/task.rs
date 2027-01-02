//! One task defines its instructions, evidence and output contracts.
use crate::{Artifact, Check, Kind, Output, paths::identifier};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

const DONE_HINT: &str = "write - **Deliverable** and - **Check** on separate Markdown lines";
const EXAMPLE_HINT: &str = "write - **Input**, - **Action**, - **Result** on separate Markdown lines. \
    Begin Input with a relative file in backticks and describe the case. A table may follow Result";

/// A reusable assignment with a checkable result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Task {
    /// category/name
    pub id: String,
    /// Short action label for this task, independent of its ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// One line describing the result.
    pub description: String,
    /// Markdown describing when the task applies.
    pub when: String,
    /// Markdown instructions independent of any particular tool.
    pub instructions: String,
    /// Two Markdown lines. Start with `- **Deliverable** ` and `- **Check** ` in order.
    pub done: String,
    /// Three Markdown bullets in order, one per line. Start each with `- **Input** `,
    /// `- **Action** ` or `- **Result** `. Begin Input with one relative file path in
    /// backticks, a space and the concrete situation. An optional Markdown table with
    /// leading and trailing pipes may follow Result.
    pub example: String,
    /// Ordered skill IDs.
    pub skills: Vec<String>,
    /// Each named deliverable must be verified before progressing.
    pub outputs: BTreeMap<String, Output>,
}

// Markdown indented four spaces is a code block, including a table or bullet inside it.
fn unindent(line: &str) -> Option<&str> {
    (!line.starts_with("    ")).then(|| line.trim_start_matches(' '))
}

fn bullets<'a, const N: usize>(
    text: &'a str,
    labels: [&str; N],
    allow_table: bool,
) -> Option<[&'a str; N]> {
    let mut lines = text.lines().map(str::trim_end).filter(|line| !line.is_empty());
    let mut values = [""; N];
    for (value, label) in values.iter_mut().zip(labels) {
        *value = unindent(lines.next()?)?.strip_prefix(label)?;
    }
    let table_row = |row: &str| row.starts_with('|') && row.ends_with('|');
    lines.all(|line| allow_table && unindent(line).is_some_and(table_row)).then_some(values)
}

fn example_file(input: &str) -> bool {
    let Some((file, _)) = input.strip_prefix('`').and_then(|s| s.split_once("` ")) else {
        return false;
    };
    !file.starts_with("~/")
        && file.split('/').all(|part| !matches!(part, "" | "." | ".."))
        && !file.contains("...")
        && !file.contains(|c: char| {
            c.is_whitespace() || c.is_control() || "\\:*?#[]{},<>|…`".contains(c)
        })
}

impl Task {
    fn require_evidence(&self) -> Result<()> {
        let done = bullets(&self.done, ["- **Deliverable** ", "- **Check** "], false);
        ensure!(
            done.is_some(),
            Error::invalid_argument(format!("{} needs a deliverable and a check", self.id))
                .field("done", DONE_HINT)
        );
        let example =
            bullets(&self.example, ["- **Input** ", "- **Action** ", "- **Result** "], true);
        ensure!(
            example.is_some_and(|[input, _, _]| example_file(input)),
            Error::invalid_argument(format!("{} needs a worked example", self.id))
                .field("example", EXAMPLE_HINT)
        );
        Ok(())
    }

    pub(crate) fn validate(&self, skills: &BTreeSet<&str>, defaults: Tasks<'_>) -> Result<()> {
        identifier("id", &self.id, 2)?;
        let fields = [&self.description, &self.when, &self.instructions, &self.done];
        ensure!(
            fields.iter().all(|s| !s.trim().is_empty()),
            Error::invalid_argument(format!(
                "{} needs description, when, instructions and done",
                self.id
            ))
        );
        self.require_evidence()?;
        self.validate_outputs(defaults)?;
        self.validate_skills(skills)
    }

    // Only project files read from disk use the old names. Frozen runs and
    // newly submitted definitions retain the exact references they supplied.
    pub(super) fn resolve_skills(
        &mut self,
        aliases: &BTreeMap<String, String>,
        keep: impl Fn(&str) -> Result<bool>,
    ) -> Result<()> {
        for (old, current) in aliases {
            let Some(index) = self.skills.iter().position(|id| id == old) else { continue };
            if keep(old)? {
                continue;
            }
            // Copied tasks can name both skills. Keep the first position and
            // collapse only this pair so validation still catches other duplicates.
            let first = if let Some(other) = self.skills.iter().position(|id| id == current) {
                self.skills.remove(index.max(other));
                index.min(other)
            } else {
                index
            };
            self.skills[first].clone_from(current);
        }
        Ok(())
    }

    fn validate_skills(&self, skills: &BTreeSet<&str>) -> Result<()> {
        let mut seen = BTreeSet::new();
        for id in &self.skills {
            identifier("skills", id, 2)?;
            ensure!(
                skills.contains(id.as_str()),
                Error::failed_precondition(format!("skill {id} required by {}", self.id))
            );
            ensure!(
                seen.insert(id),
                Error::invalid_argument(format!("duplicate skill {id} on {}", self.id))
                    .field("skills", "duplicate skill")
            );
        }
        Ok(())
    }

    fn validate_outputs(&self, defaults: Tasks<'_>) -> Result<()> {
        ensure!(
            !self.outputs.is_empty(),
            Error::invalid_argument(format!("{} needs at least one output", self.id))
        );
        for (name, output) in &self.outputs {
            identifier("output", name, 1)?;
            output.validate().with_context(|| format!("{}.{}", self.id, name))?;
        }
        ensure!(
            self.outputs.values().filter(|o| o.kind == Kind::Patch).count() <= 1,
            Error::invalid_argument("one task can produce at most one patch")
        );
        defaults.validate_output(self)
    }

    pub(crate) fn produces(&self, name: &str, kind: Kind) -> bool {
        self.outputs.get(name).is_some_and(|output| output.kind == kind)
    }

    pub(crate) fn approval(&self) -> bool {
        self.outputs.values().any(|o| o.verify.contains(&Check::Approval))
    }

    pub(crate) fn writes(&self) -> bool {
        self.outputs.values().any(Output::writes)
    }

    pub(crate) fn needs_checkout(&self) -> bool {
        self.writes()
            || self.outputs.values().flat_map(|o| &o.verify).copied().any(Check::needs_checkout)
    }

    pub(crate) fn find<'a>(tasks: &'a [Self], id: &str) -> Result<&'a Self> {
        tasks
            .iter()
            .find(|task| task.id == id)
            .with_context(|| Error::failed_precondition(format!("missing task {id}")))
    }
}

pub(crate) const POLICY_OUTPUT: &str = "specification";

/// A borrowed list of task definitions. Names are local to the task that declares them.
#[derive(Clone, Copy)]
pub(crate) struct Tasks<'a>(pub &'a [Task]);

impl<'a> Tasks<'a> {
    pub(crate) fn declares(self, id: &str, name: &str, kind: Kind) -> bool {
        Task::find(self.0, id).is_ok_and(|task| task.produces(name, kind))
    }

    pub(crate) fn approval(self, id: &str) -> bool {
        Task::find(self.0, id).is_ok_and(Task::approval)
    }

    fn validate_output(self, task: &Task) -> Result<()> {
        let single = task.outputs.len() == 1 && task.outputs.values().all(|o| !o.optional);
        if task.approval() || self.approval(&task.id) {
            ensure!(
                task.approval() && single,
                Error::invalid_argument("approval needs one required consent output")
            );
        }
        if task.id == self.lead()? {
            ensure!(
                single && Self::handoff(task),
                Error::invalid_argument("consolidation needs one required handoff output")
            );
        }
        Ok(())
    }

    /// A package review needs its source evidence even after local edits to task prose.
    pub(crate) fn check_evidence(self, task: &Task) -> Result<()> {
        let Ok(shipped) = Task::find(self.0, &task.id) else { return Ok(()) };
        for (name, output) in &shipped.outputs {
            if matches!(output.kind, Kind::Data | Kind::Annotations) {
                Self::check_output(task, name, output)?;
            }
        }
        Ok(())
    }

    fn check_output(task: &Task, name: &str, required: &Output) -> Result<()> {
        let id = &task.id;
        let present = task.outputs.get(name).is_some_and(|local| {
            local.kind == required.kind && required.verify.iter().all(|c| local.verify.contains(c))
        });
        ensure!(
            present,
            Error::invalid_argument(format!("package review needs {id}.{name} and its checks"))
        );
        Ok(())
    }

    /// The implicit review takes exactly the same fields as the consolidation command.
    fn handoff(task: &Task) -> bool {
        let Some(out) = task.outputs.get("handoff") else { return false };
        let Some(schema) = &out.schema else { return false };
        task.outputs.len() == 1
            && out.kind == Kind::Data
            && ["/properties/decision", "/properties/action", "/properties/next"]
                .iter()
                .all(|key| schema.pointer(key).is_some())
    }

    pub(crate) fn lead(self) -> Result<&'a str> {
        let mut reviews = self.0.iter().filter(|task| Self::handoff(task));
        let lead = reviews.next().context("missing lead review task")?;
        ensure!(reviews.next().is_none(), "multiple lead review tasks");
        Ok(&lead.id)
    }
}

/// Attempts for one task occurrence. Positions restart in each assignment.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct TaskState {
    /// One-based position.
    pub position: usize,
    /// Task ID.
    pub task: String,
    /// Display name from the frozen task.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Only the owner can approve this task.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub approval: bool,
    /// Occurrence name.
    pub alias: String,
    /// All attempts in chronological order.
    pub attempts: Vec<Submission>,
}

impl TaskState {
    pub(crate) fn describe(&mut self, tasks: &[Task]) {
        if let Some(definition) = tasks.iter().find(|t| t.id == self.task) {
            self.title.clone_from(&definition.title);
            self.approval = definition.approval();
        }
    }

    pub(crate) fn passed(&self) -> bool {
        self.accepted().is_some()
    }

    pub(crate) fn omissions(&self) -> impl Iterator<Item = (&str, &str)> {
        self.accepted()
            .and_then(|a| a.verification["omitted"].as_object())
            .into_iter()
            .flatten()
            .filter_map(|(name, reason)| Some((name.as_str(), reason.as_str()?)))
    }

    pub(crate) fn accepted(&self) -> Option<&Submission> {
        self.attempts.last().filter(|attempt| attempt.verdict == "passed")
    }
}

/// Recorded verification of one attempt.
#[derive(Serialize, Debug, utoipa::ToSchema)]
pub struct Submission {
    /// Attempt ID.
    pub id: i64,
    /// Time of submission.
    pub at: i64,
    /// Passed, rejected or blocked.
    pub verdict: String,
    /// Checks, exclusions and small diagnostics.
    pub verification: Value,
    /// References to the submitted data and changes.
    pub outputs: Vec<Artifact>,
}
