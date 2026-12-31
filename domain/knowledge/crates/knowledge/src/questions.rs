//! Explore meanings and behavior without granting a procedure access to project code.
use crate::view::with_revision;
use crate::{invalid, project::Design, sources::Sources};
use anyhow::{Result, ensure};
use error::Error;
use ontology::{logic, vocabulary};
use schemars::JsonSchema;
use serde::Deserialize;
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

// A comparison can yield an empty array when verbs have disjoint roots.
fn ancestors(terms: &[Term]) -> Result<Option<Vec<vocabulary::Ancestor>>> {
    let mut selected: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for term in terms {
        if let Some(id) = term.sense.as_deref() {
            selected.entry(&term.pos).or_default().push(id);
        }
    }
    let mut parents = None;
    for ids in selected.values().filter(|ids| ids.len() >= 2) {
        let group = vocabulary::ancestors(ids).map_err(invalid)?;
        parents.get_or_insert_with(Vec::new).extend(group);
    }
    Ok(parents)
}

/// Return explicit meanings and compare only validated selections of the same part of speech.
///
/// # Errors
/// Invalid input or an unavailable vocabulary.
pub fn meanings(terms: &[Term]) -> Result<Value> {
    ensure!((1..=24).contains(&terms.len()), Error::invalid_argument("ask for 1 to 24 terms"));
    let answers = terms.iter().map(Term::lookup).collect::<Result<Vec<_>>>()?;
    let mut answer = json!({
        "terms": answers,
        "vocabulary": "Adapted from Open English WordNet 2026, CC BY 4.0",
        "license": "https://github.com/opentyped/stopslop/blob/main/domain/knowledge/vocabulary/license.txt"
    });
    if let Some(parents) = ancestors(terms)? {
        answer["shared_parents"] = json!(parents);
    }
    Ok(answer)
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
    design.validate(root)?;
    for id in design.stale(&mut Sources::new(root))? {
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
