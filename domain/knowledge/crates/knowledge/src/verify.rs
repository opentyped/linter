//! Rebuild a workflow's proof from the actual checked-out design.
use crate::{CodeReference, KnowledgeView, Receipt, invalid, references::State};
use anyhow::{Context as _, Result, ensure};
use error::Error;
use ontology::{Graph, flow::Flow};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};

fn check_ids(ids: &[String], kind: &str, exists: impl Fn(&str) -> bool) -> Result<()> {
    for id in ids {
        ensure!(exists(id), Error::invalid_argument(format!("no {kind} {id}")));
    }
    Ok(())
}

fn check_receipt(value: &Value, design: &KnowledgeView) -> Result<Vec<String>> {
    let receipt = Receipt::deserialize(value).map_err(|e| {
        Error::invalid_argument("provide a graph revision and lists of IDs").caused_by(e)
    })?;
    ensure!(
        receipt.revision == design.revision,
        Error::failed_precondition("report the exact graph revision in this checkout")
    );
    let KnowledgeView { graph, references, .. } = design;
    check_ids(&receipt.assertions, "active assertion", |id| graph.assertions.contains_key(id))?;
    check_ids(&receipt.flows, "flow", |name| graph.flows.contains_key(name))?;
    check_ids(&receipt.references, "code reference", |id| references.iter().any(|r| r.id == id))?;
    Ok(receipt.flows)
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
                "unknown, unlisted or repeated scenario {flow}/{scenario}"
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

fn check_citations(graph: &Graph, stale_claims: &[String], stale_flows: &[String]) -> Result<()> {
    ensure!(
        graph.assertions.values().flat_map(|a| &a.evidence).any(|e| e.document == "goal"),
        Error::failed_precondition("cite the Goal in a current sourced assertion")
    );
    ensure!(
        stale_claims.is_empty(),
        Error::failed_precondition("review changed or missing design citations")
    );
    ensure!(
        stale_flows.is_empty(),
        Error::failed_precondition("review changed or missing flow citations")
    );
    Ok(())
}

fn check_links(links: &[CodeReference]) -> Result<()> {
    for link in links {
        ensure!(
            link.status.state == State::Current,
            Error::failed_precondition(format!(
                "review reference {} to {}",
                link.id, link.anchor.path
            ))
        );
    }
    Ok(())
}

fn check_steps(graph: &Graph, name: &str, flow: &Flow) -> Result<()> {
    for step in flow.steps.values() {
        ensure!(
            !graph.disputed(&step.assertion),
            Error::failed_precondition(format!("resolve the disputed step in {name}"))
        );
    }
    Ok(())
}

// Every saved scenario must terminate, including flows outside the submitted list.
fn replay<'a>(graph: &'a Graph, listed: &[String]) -> Result<Outcomes<'a>> {
    let mut actual = Outcomes::new();
    for (name, procedure) in &graph.flows {
        let flow = &procedure.definition;
        check_steps(graph, name, flow)?;
        let reviewed = listed.contains(name);
        for (scenario, values) in &flow.scenarios {
            let trace = flow.run(values).map_err(invalid)?;
            if reviewed {
                actual.insert((name.as_str(), scenario.as_str()), trace.outcome);
            }
        }
    }
    Ok(actual)
}

/// Check a working graph before submission and again before publishing a merged patch.
/// A report can contain other deliverables alongside the revision and the cited IDs.
///
/// # Errors
/// Missing Goal evidence, broken references, stale citations, a failed scenario or an
/// inconsistent handoff.
pub fn verify(root: &Path, graph: &str, report: Option<&Value>) -> Result<()> {
    let design = KnowledgeView::read(root, graph, None, None, &BTreeMap::new())?;
    let listed = report.map(|value| check_receipt(value, &design)).transpose()?.unwrap_or_default();
    let behavior = report.filter(|v| v.get("flows").is_some());
    ensure!(
        behavior.is_none() || !listed.is_empty() || design.graph.flows.is_empty(),
        Error::failed_precondition("report named scenarios for the saved flows")
    );
    check_citations(&design.graph, &design.stale, &design.stale_flows)?;
    check_links(&design.references)?;
    let actual = replay(&design.graph, &listed)?;
    behavior.map_or(Ok(()), |value| corroborate(&value["outcomes"], actual))
}
