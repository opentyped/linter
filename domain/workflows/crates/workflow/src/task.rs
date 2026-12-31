//! One task defines its instructions, evidence and output contracts.
use crate::{Check, Kind, Output, builtin, paths::identifier};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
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

fn bullets<'a, const N: usize>(
    text: &'a str,
    labels: [&str; N],
    allow_table: bool,
) -> Option<[&'a str; N]> {
    let mut lines = text.lines().map(str::trim_end).filter(|line| !line.is_empty());
    let mut values = [""; N];
    for (value, label) in values.iter_mut().zip(labels) {
        let line = lines.next()?;
        let bullet = line.trim_start_matches(' ');
        if line.len() - bullet.len() > 3 {
            return None;
        }
        *value = bullet.strip_prefix(label)?;
    }
    lines
        .all(|line| {
            allow_table
                && !line.starts_with("    ")
                && line.trim_start_matches(' ').starts_with('|')
                && line.ends_with('|')
        })
        .then_some(values)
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

    pub(crate) fn validate(&self, skills: &BTreeSet<&str>) -> Result<()> {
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
        self.validate_outputs()?;
        self.validate_skills(skills)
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

    fn validate_outputs(&self) -> Result<()> {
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
        self.validate_required_output()
    }

    fn validate_required_output(&self) -> Result<()> {
        let approval = self.approval();
        let single = self.outputs.len() == 1 && self.outputs.values().all(|o| !o.optional);
        if approval || self.id == builtin::APPROVAL {
            let message = "approval needs one required consent output";
            ensure!(approval && single, Error::invalid_argument(message));
        }
        if self.id == builtin::CONSOLIDATE {
            let message = "consolidation needs one required handoff output";
            let handoff = self.outputs.get("handoff").is_some_and(|o| o.kind == Kind::Data);
            ensure!(single && handoff, Error::invalid_argument(message));
        }
        Ok(())
    }

    pub(crate) fn approval(&self) -> bool {
        self.outputs.values().any(|o| o.verify.contains(&Check::Approval))
    }

    pub(crate) fn writes(&self) -> bool {
        self.outputs.values().any(Output::writes)
    }

    pub(crate) fn needs_checkout(&self) -> bool {
        let checks =
            [Check::Tests, Check::Build, Check::Architecture, Check::Source, Check::Coverage];
        self.writes() || self.outputs.values().flat_map(|o| &o.verify).any(|c| checks.contains(c))
    }

    pub(crate) fn find<'a>(tasks: &'a [Self], id: &str) -> Result<&'a Self> {
        tasks
            .iter()
            .find(|task| task.id == id)
            .with_context(|| Error::failed_precondition(format!("missing task {id}")))
    }
}
