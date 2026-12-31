//! Rebuild a workflow's proof from the actual checked-out design.
use crate::{CodeReference, Receipt, flows, invalid, project::Design, sources::Sources};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use ontology::{Graph, flow::Procedure};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

fn check_ids(ids: &[String], kind: &str, exists: impl Fn(&str) -> bool) -> Result<()> {
    for id in ids {
        ensure!(exists(id), Error::invalid_argument(format!("no {kind} {id}")));
    }
    Ok(())
}

fn check_receipt(
    value: &Value,
    design: &Design,
    procedures: &BTreeMap<String, Procedure>,
) -> Result<()> {
    let receipt = Receipt::deserialize(value).map_err(|e| {
        Error::invalid_argument("provide a graph revision and lists of IDs").caused_by(e)
    })?;
    if let Some(overview) = value.get("overview") {
        check_overview(&design.graph, overview)?;
    }
    let Design { graph, references, .. } = design;
    check_ids(&receipt.assertions, "active assertion", |id| graph.assertions.contains_key(id))?;
    check_ids(&receipt.pending, "competing assertion", |id| graph.pending.contains_key(id))?;
    check_ids(&receipt.flows, "related flow", |id| procedures.contains_key(id))?;
    check_ids(&receipt.references, "code reference", |id| references.contains_key(id))
}

fn check_overview(graph: &Graph, overview: &Value) -> Result<()> {
    ensure!(
        overview == &serde_json::json!(graph.guide.overview),
        Error::failed_precondition("report the saved overview in reading order")
    );
    ensure!(
        graph.guide.overview.iter().any(|id| {
            graph.assertions[id].evidence.iter().any(|source| source.document == "goal")
        }),
        Error::failed_precondition("include a relationship from the Goal in the overview")
    );
    Ok(())
}

type Outcomes<'a> = BTreeMap<(&'a str, &'a str), String>;

#[derive(Deserialize)]
struct ReportedOutcome<'a> {
    flow: &'a str,
    scenario: &'a str,
    outcome: &'a str,
}

impl<'a> ReportedOutcome<'a> {
    // Consume each replay once. A duplicate cannot stand in for an omitted example.
    fn compare(self, actual: &mut Outcomes<'a>) -> Result<()> {
        let Self { flow, scenario, outcome } = self;
        let label = actual.remove(&(flow, scenario)).with_context(|| {
            Error::invalid_argument(format!(
                "unknown, unrelated or repeated scenario {flow}/{scenario}"
            ))
        })?;
        ensure!(
            outcome == label,
            Error::failed_precondition(format!("scenario {flow}/{scenario} ended with {label:?}"))
        );
        Ok(())
    }
}

fn corroborate<'a>(value: &'a Value, mut actual: Outcomes<'a>) -> Result<()> {
    let rows = Vec::<ReportedOutcome>::deserialize(value).map_err(|e| {
        Error::invalid_argument("provide a flow, scenario and outcome for each example")
            .caused_by(e)
    })?;
    for row in rows {
        row.compare(&mut actual)?;
    }
    if let Some(((flow, scenario), _)) = actual.first_key_value() {
        return Err(
            Error::invalid_argument(format!("missing outcome for {flow}/{scenario}")).into()
        );
    }
    Ok(())
}

fn check_citations(graph: &Graph, stale_claims: &[String]) -> Result<()> {
    ensure!(
        graph.assertions.values().flat_map(|a| &a.evidence).any(|e| e.document == "goal"),
        Error::failed_precondition("cite the Goal in a current sourced assertion")
    );
    ensure!(
        stale_claims.is_empty(),
        Error::failed_precondition("review changed or missing design citations")
    );
    Ok(())
}

// A graph revision says nothing about the independent procedures that visit its nodes.
fn replay(procedures: &BTreeMap<String, Procedure>) -> Result<Outcomes<'_>> {
    let mut actual = Outcomes::new();
    for (name, procedure) in procedures {
        let flow = &procedure.definition;
        for (scenario, values) in &flow.scenarios {
            let trace = flow.run(values).map_err(invalid)?;
            actual.insert((name.as_str(), scenario.as_str()), trace.outcome);
        }
    }
    Ok(actual)
}

/// Check a working graph before submission and again before publishing a merged patch.
/// A report must identify this graph and revision. If it reports outcomes, every
/// saved scenario of every flow visiting this graph must appear exactly once.
///
/// # Errors
/// Missing Goal evidence, broken references, stale citations, a failed scenario or an
/// inconsistent handoff.
pub fn verify(root: &Path, graph: &str, report: Option<&Value>) -> Result<()> {
    let (design, revision) = Design::read(root, graph, None)?;
    design.validate(root)?;
    let procedures = flows::for_graph(root, graph)?;
    if let Some(value) = report {
        ensure!(
            value["graph"] == graph,
            Error::failed_precondition(format!("report the selected graph {graph}"))
        );
        ensure!(
            value["revision"] == revision,
            Error::failed_precondition("report the exact graph revision in this checkout")
        );
        check_receipt(value, &design, &procedures)?;
    }
    check_citations(&design.graph, &design.stale(&mut Sources::new(root))?)?;
    CodeReference::verify(root, design.references)?;
    let actual = replay(&procedures)?;
    if let Some(outcomes) = report.and_then(|value| value.get("outcomes")) {
        corroborate(outcomes, actual)?;
    }
    Ok(())
}
