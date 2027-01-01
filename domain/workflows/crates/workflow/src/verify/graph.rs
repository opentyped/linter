//! Graph reports describe one identity from the chosen ontology through the final review.
use crate::{Artifact, Catalog, Check, Run, Task, catalog::execution, embedded::Role};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

/// Resolve the contract from the embedded workflow. A project may omit a publication,
/// but cannot select a different output as evidence for a built-in check.
pub(super) struct Report {
    stage: &'static str,
    task: &'static str,
    output: &'static str,
    check: Check,
    pub(super) input: Option<(String, &'static str)>,
}

impl Report {
    fn schedule(workflow: &str) -> Result<Vec<Self>> {
        let catalog = Catalog::builtin()?;
        let Some(flow) = catalog.workflows.iter().find(|f| f.id == workflow) else {
            return Ok(Vec::new());
        };
        let mut reports = Vec::new();
        let mut previous = None;
        for (stage, group, task) in flow.occurrences() {
            let definition = Task::find(&catalog.tasks, task.id())?;
            for (output, value) in &definition.outputs {
                let Some(check) = value.graph_check() else { continue };
                let input = previous.clone();
                reports.push(Self { stage: &stage.name, task: task.id(), output, check, input });
                if check != Check::Knowledge {
                    continue;
                }
                let key = format!("{}.{}.{}.{output}", stage.name, group.name, task.alias());
                previous = value.graph_evidence().map(|field| (key, field));
            }
        }
        Ok(reports)
    }

    pub(super) fn find(workflow: &str, stage: &str, output: &str) -> Result<Option<Self>> {
        Ok(Self::schedule(workflow)?.into_iter().find(|r| r.stage == stage && r.output == output))
    }

    /// The last verified edit remains authoritative after a read-only review.
    pub(super) fn latest_change(run: &Run) -> Result<Option<&Artifact>> {
        let reports = Self::schedule(&run.header.name)?;
        Ok(reports
            .iter()
            .rev()
            .filter(|report| report.check == Check::Knowledge)
            .find_map(|report| run.latest_output(report.task, report.output)))
    }
}

// A merge may change a flow's source or its graph even when the procedure itself is untouched.
pub(super) fn verify_design(root: &Path, run: &Run, dir: &Path) -> Result<()> {
    if let Some(output) = Report::latest_change(run)? {
        let report = output.read_json(root)?;
        model(root, run, dir, &report)?;
        verify(dir, &report)?;
    }
    Ok(())
}

fn graph_name(value: &Value) -> Result<&str> {
    value["graph"].as_str().context(Error::invalid_argument("provide the graph name"))
}

/// A report identifies one working graph. Copies can have identical revisions and IDs.
pub(super) fn verify(dir: &Path, value: &Value) -> Result<BTreeSet<String>> {
    let name = graph_name(value)?;
    let mut paths = BTreeSet::from([knowledge::path(name)?]);
    knowledge::verify(dir, name, Some(value))?;
    // A replayed outcome proves both the flow's identity and its use of this graph.
    if let Some(rows) = value["outcomes"].as_array() {
        for row in rows {
            let flow = row["flow"].as_str().context("missing verified flow name")?;
            paths.insert(format!("{}/{flow}.yaml", knowledge::FLOWS));
        }
    } else if value.get("overview").is_some() {
        let ontology = knowledge::graph_ontology(dir, name)?;
        paths.insert(format!("{}/{ontology}.yaml", knowledge::ONTOLOGIES));
    }
    Ok(paths)
}

#[derive(Deserialize)]
struct Selection {
    graph: String,
    ontology: String,
}

impl Selection {
    fn verify(self, dir: &Path, reported: &str) -> Result<()> {
        let Self { graph, ontology } = self;
        ensure!(
            reported == graph,
            Error::failed_precondition(format!("report the graph chosen in coverage ({graph})"))
        );
        let actual = knowledge::graph_ontology(dir, &graph)?;
        ensure!(
            actual == ontology,
            Error::failed_precondition(format!(
                "use the ontology chosen in coverage ({ontology}) for graph {graph}, found {actual}"
            ))
        );
        Ok(())
    }
}

/// Editing code links can advance the graph revision. Its identity and ontology stay fixed.
pub(super) fn model(root: &Path, run: &Run, dir: &Path, report: &Value) -> Result<()> {
    let Some(output) = run.latest_output(execution()?.task(Role::Ontology)?, "ontology") else {
        return Ok(());
    };
    let selection = Selection::deserialize(output.read_json(root)?)?;
    selection.verify(dir, graph_name(report)?)
}

/// A writer can legitimately change the graph after receiving the previous report.
pub(super) fn verify_baseline(
    git: &snapshots::Repository,
    base: &str,
    value: &Value,
    report: &Value,
) -> Result<()> {
    let graph = graph_name(report)?;
    ensure!(
        graph_name(value)? == graph,
        Error::failed_precondition(format!("continue the previously reported graph {graph}"))
    );
    let baseline = git.file(base, &knowledge::path(graph)?)?;
    ensure!(
        report["revision"] == hash::Sha256::of(&baseline).to_string(),
        Error::failed_precondition(format!(
            "graph {graph} at stage start does not match the previous report"
        ))
    );
    Ok(())
}
