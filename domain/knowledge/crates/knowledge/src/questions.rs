//! Explore meanings and behavior without granting a procedure access to project code.
use crate::view::with_revision;
use crate::{CodeReference, Target, discussion::Discussion, invalid, project::Design};
use anyhow::{Result, ensure};
use error::Error;
use ontology::{Evidence, Triple, flow::Flow, logic, vocabulary};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

/// A concrete term from the proposed relationship.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Term {
    /// Noun or infinitive verb, retaining domain qualifiers.
    name: String,
    /// n for a noun, v for a verb.
    pos: String,
    /// Optional candidate ID. Supply to see every broader meaning of this sense.
    sense: Option<String>,
}

impl Term {
    fn lookup(&self) -> Result<Value> {
        ensure!(!self.name.trim().is_empty(), Error::invalid_argument("expected a term"));
        let terms = vocabulary::Lookup::find(&self.name, &self.pos).map_err(invalid)?;
        let choices = self.select(terms.choices)?;
        Ok(json!({"name":self.name, "pos":self.pos,"broader":terms.broader,"candidates":choices}))
    }

    fn select(&self, choices: Vec<vocabulary::Candidate>) -> Result<Vec<Value>> {
        if let Some(id) = &self.sense {
            let item = choices.into_iter().find(|c| &c.id == id).ok_or_else(|| {
                Error::invalid_argument(format!("no such sense for {}", self.name))
            })?;
            return Ok(vec![json!(item)]);
        }
        Ok(choices
            .into_iter()
            .map(|c| json!({"id":c.id, "words":c.words, "gloss": c.gloss}))
            .collect())
    }
}

/// Return explicit meanings. An empty set invites abstention.
///
/// # Errors
/// Invalid input or an unavailable vocabulary.
pub fn meanings(terms: &[Term]) -> Result<Value> {
    ensure!((1..=24).contains(&terms.len()), Error::invalid_argument("ask for 1 to 24 terms"));
    let answers = terms.iter().map(Term::lookup).collect::<Result<Vec<_>>>()?;
    Ok(json!({
        "terms": answers,
        "vocabulary": "Adapted from Open English WordNet 2026, CC BY 4.0",
        "license": "https://github.com/opentyped/stopslop/blob/main/domain/knowledge/vocabulary/license.txt"
    }))
}

/// Evaluate the current policies. A stale obligation must never authorize an action.
///
/// # Errors
/// The scenario is invalid, evidence is outdated or a rule has a broken reference.
pub fn evaluate(
    root: &Path,
    graph: &str,
    version: Option<&str>,
    scenario: &Value,
) -> Result<Value> {
    ensure!(scenario.is_object(), Error::invalid_argument("expected an object of observed values"));
    let (design, revision) = Design::read(root, graph, version)?;
    design.validate()?;
    for id in design.stale(root)? {
        ensure!(
            design.graph.assertions.get(&id).is_none_or(|claim| claim.rule.is_none()),
            Error::failed_precondition(format!(
                "review the citation for policy {id} before evaluation"
            ))
        );
    }
    let result = json!({"results":logic::simulate(&design.graph,scenario)});
    Ok(with_revision(graph, version, revision, result))
}

#[derive(Serialize)]
struct FlowSummary<'a> {
    name: &'a str,
    description: &'a str,
    start: &'a str,
    steps: Vec<&'a str>,
    scenarios: Vec<&'a str>,
}

impl<'a> FlowSummary<'a> {
    fn select(name: &'a str, flow: &'a Flow, assertion: Option<&str>) -> Option<Self> {
        let steps: Vec<_> = flow
            .steps
            .iter()
            .filter(|(_, s)| assertion.is_none_or(|id| id == s.assertion))
            .map(|(key, _)| key.as_str())
            .collect();
        (!steps.is_empty()).then(|| Self {
            name,
            description: &flow.description,
            start: &flow.start,
            steps,
            scenarios: flow.scenarios.keys().map(String::as_str).collect(),
        })
    }
}

#[derive(Serialize)]
struct FlowDetails<'a> {
    name: &'a str,
    source: &'a Evidence,
    source_stale: bool,
    definition: &'a Flow,
    assertions: BTreeMap<&'a str, &'a Triple>,
    stale: Vec<String>,
    disputed: Vec<&'a str>,
    references: Vec<CodeReference>,
    #[serde(flatten)]
    notes: Discussion<'a>,
}

fn details(root: &Path, name: &str, mut design: Design) -> Result<Value> {
    let stale = design.stale(root)?;
    let references = std::mem::take(&mut design.references);
    let procedure = design.flow(name)?;
    let definition = &procedure.definition;
    let assertions: BTreeMap<_, _> = definition
        .steps
        .values()
        .map(|s| (s.assertion.as_str(), &design.graph.assertions[&s.assertion].triple))
        .collect();
    let stale = stale.into_iter().filter(|id| assertions.contains_key(id.as_str())).collect();
    let disputed = assertions.keys().copied().filter(|id| design.graph.disputed(id)).collect();
    let relevant = |target: &Target| match target {
        Target::Step { flow, .. } => flow == name,
        Target::Assertion(id) => assertions.contains_key(id.as_str()),
        Target::Concept(_) => false,
    };
    let links = references.into_iter().filter(|(_, l)| relevant(&l.target)).collect();
    let notes = design.notes.iter().filter(|note| relevant(&note.target)).collect();
    let references = CodeReference::inspect(root, links)?;
    Ok(serde_json::to_value(FlowDetails {
        notes,
        name,
        source: &procedure.source,
        source_stale: !crate::sources::Sources::new(root).current(&procedure.source)?,
        definition,
        assertions,
        stale,
        disputed,
        references,
    })?)
}

/// List applications of a definition or inspect one named procedure with its steps.
///
/// # Errors
/// Unknown flow, invalid saved graph or unreadable project files.
pub fn procedures(
    root: &Path,
    graph: &str,
    version: Option<&str>,
    name: Option<&str>,
    assertion: Option<&str>,
) -> Result<Value> {
    let (design, revision) = Design::read(root, graph, version)?;
    design.validate()?;
    let result = if let Some(name) = name {
        ensure!(assertion.is_none(), Error::invalid_argument("use name or assertion separately"));
        details(root, name, design)?
    } else {
        let flows: Vec<_> = design
            .graph
            .flows
            .iter()
            .filter_map(|(name, flow)| FlowSummary::select(name, &flow.definition, assertion))
            .collect();
        json!({"flows":flows, "stale_flows": design.stale_flows(root)?})
    };
    Ok(with_revision(graph, version, revision, result))
}
