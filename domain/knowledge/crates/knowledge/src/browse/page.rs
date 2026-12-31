//! Compact summaries and evidence for the selected relationships.
use super::filter::Origin;
use crate::{CodeReference, KnowledgeView, Target, discussion::Discussion};
use anyhow::Result;
use ontology::{Assertion, Entity, Pending};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct Page<'a> {
    pub(super) graph: &'a str,
    pub(super) version: Option<&'a str>,
    pub(super) view: &'a KnowledgeView,
    pub(super) ids: BTreeSet<&'a str>,
    pub(super) disputed: BTreeSet<String>,
    pub(super) focus: Option<&'a str>,
}

#[derive(Serialize)]
struct Totals {
    notes: usize,
    assertions: usize,
    concepts: usize,
    pending: usize,
    references: usize,
    entities: usize,
}

impl From<&KnowledgeView> for Totals {
    fn from(view: &KnowledgeView) -> Self {
        let g = &view.graph;
        Self {
            notes: view.notes.len(),
            assertions: g.assertions.len(),
            concepts: view.entities.concepts.len(),
            pending: g.pending.len(),
            references: view.references.len(),
            entities: g.entities.len(),
        }
    }
}

#[derive(Serialize)]
struct Relationship<'a> {
    #[serde(flatten)]
    claim: &'a Assertion,
    terms: &'a [String; 3],
    #[serde(skip_serializing_if = "Option::is_none")]
    prerequisites: Option<&'a BTreeSet<String>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    disputed: bool,
}

#[derive(Serialize)]
pub(super) struct Neighborhood<'a> {
    /// Full reads include complete membership so an edit can replace the whole map.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    containers: &'a BTreeMap<String, Vec<String>>,
    edges: Vec<Value>,
    assertions: BTreeMap<&'a str, Relationship<'a>>,
    pending: BTreeMap<&'a str, &'a Pending>,
    concepts: BTreeMap<&'a str, Value>,
    uses: Vec<Value>,
    references: Vec<&'a CodeReference>,
    #[serde(flatten)]
    notes: Discussion<'a>,
}

#[derive(Serialize)]
struct Node<'a> {
    concept: &'a str,
    #[serde(flatten)]
    entity: &'a Entity,
}

#[derive(Serialize)]
struct Inventory<'a> {
    counts: Totals,
    ontology: &'a str,
    purpose: &'a str,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    entities: BTreeMap<&'a str, Node<'a>>,
    /// Selected relationships on this page, in the author's order.
    overview: Vec<&'a String>,
    questions: &'a BTreeSet<String>,
    stale: Vec<&'a String>,
}

#[derive(Serialize)]
struct SearchPage<'a, T> {
    graph_name: &'a str,
    version: Option<&'a str>,
    revision: &'a str,
    #[serde(flatten)]
    inventory: Inventory<'a>,
    depth: usize,
    max_depth: usize,
    matches: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<usize>,
    #[serde(flatten)]
    items: T,
}

impl Page<'_> {
    fn displayed_terms(&self) -> BTreeSet<String> {
        let view = self.view;
        self.ids
            .iter()
            .flat_map(|id| {
                if let Some(active) = view.entities.terms.get(*id) {
                    active.clone()
                } else {
                    view.graph.pending[*id].assertion.terms()
                }
            })
            .collect()
    }

    fn entities(&self) -> BTreeMap<&str, Node<'_>> {
        let ids = &self.view.entities.entity_ids;
        let terms = self.displayed_terms();
        let mut entries = BTreeMap::new();
        for (name, entity) in &self.view.graph.entities {
            let id = &ids[name];
            if !terms.contains(id) && self.focus != Some(id.as_str()) {
                continue;
            }
            entries.insert(name.as_str(), Node { concept: id, entity });
        }
        entries
    }

    pub(super) fn summary(&self) -> Value {
        let statements: BTreeMap<_, _> =
            self.ids.iter().map(|&id| (id, self.statement(id))).collect();
        json!({"statements":statements})
    }

    fn statement(&self, id: &str) -> Value {
        let graph = &self.view.graph;
        let (claim, origin) = match graph.assertions.get(id) {
            Some(a) if a.proposal.is_some() => (a, Origin::Proposed),
            Some(a) => (a, Origin::Sourced),
            None => (&graph.pending[id].assertion, Origin::Pending),
        };
        let documents: BTreeSet<_> = claim.evidence.iter().map(|e| &e.document).collect();
        json!({
            "triple":claim.triple, "origin":origin, "documents":documents,
            "has_rule":claim.rule.is_some(), "disputed":self.disputed.contains(id),
        })
    }

    fn groups(&self) -> Vec<Value> {
        let mut edges = Vec::new();
        for edge in &self.view.projection.edges {
            let members: Vec<_> =
                edge.members.iter().filter(|id| self.ids.contains(id.as_str())).collect();
            if !members.is_empty() {
                let modes: BTreeSet<_> =
                    members.iter().map(|id| self.view.graph.assertions[*id].label()).collect();
                edges.push(json!({"labels":edge.labels,"ids":edge.ids, "modes":modes,"members":members,"total":edge.members.len()}));
            }
        }
        edges
    }

    fn concepts(&self) -> BTreeMap<&str, Value> {
        let terms = self.ids.iter().filter_map(|id| self.view.entities.terms.get(*id)).flatten();
        // A declared entity can have its own links and discussion without an active claim.
        let focus = self.focus.filter(|id| self.view.entities.concepts.contains_key(*id));
        terms.map(String::as_str).chain(focus).map(|term| {
            let c=&self.view.entities.concepts[term];
            let sense=c.paths.first().and_then(|path|path.last());
            let item=if self.focus==Some(term) {
                json!(c)
            } else {
                json!({"name":c.name,"pos":c.pos,"sense":sense.map(|s|&s.id),"broader":c.broader})
            };
            (term,item)
        }).collect()
    }

    fn uses(&self) -> Vec<Value> {
        let entities = self.entities();
        self.view
            .flow_links
            .iter()
            .filter(|link| entities.contains_key(link.entity.as_str()))
            .map(|link| json!(link))
            .collect()
    }

    fn claims(&self) -> BTreeMap<&str, Relationship<'_>> {
        let g = &self.view.graph;
        let mut claims = BTreeMap::new();
        for &id in &self.ids {
            let Some(claim) = g.assertions.get(id) else { continue };
            let value = Relationship {
                claim,
                terms: &self.view.entities.terms[id],
                prerequisites: g.prerequisites.get(id),
                disputed: self.disputed.contains(id),
            };
            claims.insert(id, value);
        }
        claims
    }

    pub(super) fn neighborhood<'a>(&'a self, links: Vec<&'a CodeReference>) -> Neighborhood<'a> {
        let view = self.view;
        let concepts = self.concepts();
        let visible = |target: &Target| match target {
            Target::Concept(id) => concepts.contains_key(id.as_str()),
            Target::Assertion(id) => self.ids.contains(id.as_str()),
            Target::Step { .. } => false,
        };
        let references = links.into_iter().filter(|link| visible(&link.target)).collect();
        let notes = view.notes.iter().filter(|note| visible(&note.target)).collect();
        let pending = self
            .ids
            .iter()
            .filter_map(|id| view.graph.pending.get(*id).map(|p| (*id, p)))
            .collect();
        Neighborhood {
            containers: &view.graph.guide.containers,
            edges: self.groups(),
            assertions: self.claims(),
            pending,
            concepts,
            uses: self.uses(),
            references,
            notes,
        }
    }

    pub(super) fn render(
        &self,
        items: impl Serialize,
        matches: usize,
        next: Option<usize>,
    ) -> Result<Value> {
        let view = self.view;
        let guide = &view.graph.guide;
        Ok(serde_json::to_value(SearchPage {
            graph_name: self.graph,
            version: self.version,
            revision: &view.revision,
            inventory: Inventory {
                counts: Totals::from(view),
                ontology: &view.graph.ontology,
                purpose: &view.graph.purpose,
                entities: self.entities(),
                overview: guide
                    .overview
                    .iter()
                    .filter(|id| self.ids.contains(id.as_str()))
                    .collect(),
                questions: &guide.questions,
                stale: view
                    .documents
                    .stale
                    .iter()
                    .filter(|id| self.ids.contains(id.as_str()))
                    .collect(),
            },
            depth: view.projection.depth,
            max_depth: view.projection.max_depth,
            matches,
            next,
            items,
        })?)
    }
}
