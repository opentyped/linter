//! Answer a design question with a bounded neighborhood of concrete relationships.
use crate::view::Window;
use crate::{CodeReference, KnowledgeView, MAIN, Target, discussion::Discussion};
use anyhow::Result;
use ontology::{Assertion, Edge, Pending, norm};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// Narrow a design review to a kind of evidence.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// Claims quoted from a document.
    Sourced,
    /// Proposed refinements with a rationale.
    Proposed,
    /// Competing claims awaiting a decision.
    Pending,
}

/// Select a neighborhood without losing concrete member IDs at broader depths.
#[derive(Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Browse {
    /// Named graph. Defaults to main.
    pub graph: Option<String>,
    /// Read a named snapshot. Omit for the working graph.
    pub version: Option<String>,
    /// Return a compact inventory. Follow a returned ID with focus and omit summary for details.
    #[serde(default)]
    pub summary: bool,
    #[serde(flatten)]
    filter: Filter,
    /// Word sense depth, zero for all meanings together. Omit for individual meanings.
    pub depth: Option<usize>,
    /// Optional per-concept depth overrides keyed by concrete concept ID.
    #[serde(default)]
    pub pins: BTreeMap<String, usize>,
    #[serde(flatten)]
    window: Window,
}

#[derive(Default, Deserialize, JsonSchema)]
struct Filter {
    /// Require a citation from this document ID, for example "goal".
    pub document: Option<String>,
    /// Match text in nouns, verbs, participants, quotations or proposed explanations.
    pub query: Option<String>,
    /// Inspect an assertion ID, concept ID or a displayed sense ID at this depth.
    pub focus: Option<String>,
    /// Show only claims of this origin.
    pub origin: Option<Origin>,
    /// Restrict to a repository path that implements a concept, assertion or flow step.
    pub path: Option<String>,
    /// Limit linked code to this declaration. Accepts qualified names.
    pub declaration: Option<String>,
}

impl Browse {
    /// Include reverse implementation links, pending interpretations and local uses in flows.
    ///
    /// # Errors
    /// Invalid filters, invalid design, unreadable sources or broken vocabulary.
    pub fn read(&self, root: &Path) -> Result<Value> {
        let limit = self.window.limit()?;
        let graph = self.graph.as_deref().unwrap_or(MAIN);
        let version = self.version.as_deref();
        let view = KnowledgeView::read(root, graph, version, self.depth, &self.pins)?;
        let links = self.filter.links(&view);
        let matches = self.filter.matches(&view, &links);
        let count = matches.len();
        let ids = matches.into_iter().skip(self.window.offset).take(limit).collect();
        let page = Page { view: &view, ids, focus: self.filter.focus.as_deref(), graph, version };
        let next = self.window.next(page.ids.len(), count);
        if self.summary {
            page.render(page.summary(), count, next)
        } else {
            page.render(page.neighborhood(links), count, next)
        }
    }
}

impl Filter {
    fn matches<'a>(&self, view: &'a KnowledgeView, links: &[&CodeReference]) -> Vec<&'a str> {
        let query = self.query.as_deref().map(norm);
        let mut selected = Vec::new();
        for edge in &view.projection.edges {
            let ids = edge.members.iter().filter(|id| {
                self.includes(view, edge, id)
                    && self.linked(view, links, id)
                    && self.matches_claim(query.as_deref(), &view.graph.assertions[*id])
            });
            selected.extend(ids.map(String::as_str));
        }
        selected.extend(self.candidates(view, query.as_deref()));
        selected
    }

    fn includes(&self, view: &KnowledgeView, edge: &Edge, id: &str) -> bool {
        let proposed = view.graph.assertions[id].proposal.is_some();
        let kind = if proposed { Origin::Proposed } else { Origin::Sourced };
        self.origin.is_none_or(|o| o == kind)
            && self.focus.as_ref().is_none_or(|key| {
                key == id || view.terms[id].contains(key) || edge.ids.contains(key)
            })
    }

    fn matches_claim(&self, query: Option<&str>, item: &Assertion) -> bool {
        self.document.as_ref().is_none_or(|doc| item.evidence.iter().any(|e| &e.document == doc))
            && matches_text(query, item)
    }

    fn linked(&self, view: &KnowledgeView, links: &[&CodeReference], id: &str) -> bool {
        (self.path.is_none() && self.declaration.is_none())
            || links.iter().any(|r| applies(view, &r.target, id, &view.terms[id]))
    }

    fn links<'a>(&self, view: &'a KnowledgeView) -> Vec<&'a CodeReference> {
        let name = self.declaration.as_deref().map(|n| n.replace("::", "."));
        view.references
            .iter()
            .filter(|link| {
                self.path.as_ref().is_none_or(|p| p == &link.anchor.path)
                    && name.as_deref().is_none_or(|n| link.matches(n))
            })
            .collect()
    }

    fn candidates<'a>(&self, view: &'a KnowledgeView, query: Option<&str>) -> Vec<&'a str> {
        if self.path.is_some()
            || self.declaration.is_some()
            || self.origin.is_some_and(|o| o != Origin::Pending)
        {
            return vec![];
        }
        view.graph
            .pending
            .iter()
            .filter(|(id, item)| {
                self.focus.as_ref().is_none_or(|key| {
                    key == *id
                        || item.conflicts.contains(key)
                        || item.assertion.terms().contains(key)
                }) && self.matches_claim(query, &item.assertion)
            })
            .map(|(id, _)| id.as_str())
            .collect()
    }
}

fn matches_text(query: Option<&str>, item: &Assertion) -> bool {
    let Some(text) = query else { return true };
    let t = &item.triple;
    let sentence = format!("{} {} {}", t.subject, t.predicate, t.object);
    norm(&sentence).contains(text)
        || t.participants
            .iter()
            .any(|p| norm(&p.entity).contains(text) || norm(&p.role).contains(text))
        || item.evidence.iter().any(|e| norm(&e.quote).contains(text))
        || item.proposal.as_ref().is_some_and(|reason| norm(reason).contains(text))
}

fn applies(view: &KnowledgeView, target: &Target, id: &str, terms: &[String]) -> bool {
    match target {
        Target::Concept(term) => terms.contains(term),
        Target::Assertion(key) => key == id,
        Target::Step { flow, step } => {
            view.graph.flows[flow].definition.steps[step].assertion == id
        }
    }
}

struct Page<'a> {
    graph: &'a str,
    version: Option<&'a str>,
    view: &'a KnowledgeView,
    ids: BTreeSet<&'a str>,
    focus: Option<&'a str>,
}

#[derive(Serialize)]
struct Totals {
    notes: usize,
    assertions: usize,
    concepts: usize,
    pending: usize,
    references: usize,
    flows: usize,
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
struct Neighborhood<'a> {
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
struct Inventory<'a> {
    graph_name: &'a str,
    version: Option<&'a str>,
    revision: &'a str,
    counts: Totals,
    questions: &'a BTreeSet<String>,
    flows: Vec<&'a String>,
    stale_flows: &'a [String],
}

#[derive(Serialize)]
struct SearchPage<'a, T> {
    #[serde(flatten)]
    inventory: Inventory<'a>,
    stale: Vec<&'a String>,
    depth: usize,
    max_depth: usize,
    matches: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    next: Option<usize>,
    #[serde(flatten)]
    items: T,
}

impl Page<'_> {
    fn summary(&self) -> Value {
        let graph = &self.view.graph;
        let mut statements = BTreeMap::new();
        for &id in &self.ids {
            let (claim, origin) = match graph.assertions.get(id) {
                Some(a) if a.proposal.is_some() => (a, Origin::Proposed),
                Some(a) => (a, Origin::Sourced),
                None => (&graph.pending[id].assertion, Origin::Pending),
            };
            let documents: BTreeSet<_> = claim.evidence.iter().map(|e| &e.document).collect();
            statements.insert(
                id,
                json!({
                    "triple":claim.triple, "origin":origin, "documents":documents,
                    "has_rule":claim.rule.is_some(), "disputed":graph.disputed(id),
                }),
            );
        }
        json!({"statements":statements})
    }

    fn totals(&self) -> Totals {
        let g = &self.view.graph;
        Totals {
            notes: self.view.notes.len(),
            assertions: g.assertions.len(),
            concepts: self.view.concepts.len(),
            pending: g.pending.len(),
            references: self.view.references.len(),
            flows: g.flows.len(),
        }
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
        let terms = self.ids.iter().filter_map(|id| self.view.terms.get(*id)).flatten();
        terms.map(|term| {
            let c=&self.view.concepts[term];
            let sense=c.paths.first().and_then(|path|path.last());
            let item=if self.focus==Some(term) {
                json!(c)
            } else {
                json!({"name":c.name,"pos":c.pos,"sense":sense.map(|s|&s.id),"broader":c.broader})
            };
            (term.as_str(),item)
        }).collect()
    }

    fn uses(&self) -> Vec<Value> {
        let mut uses = vec![];
        for (flow, procedure) in &self.view.graph.flows {
            for (step, place) in &procedure.definition.steps {
                if self.ids.contains(place.assertion.as_str()) {
                    uses.push(json!({"flow":flow, "step":step, "assertion": place.assertion}));
                }
            }
        }
        uses
    }

    fn claims(&self) -> BTreeMap<&str, Relationship<'_>> {
        let g = &self.view.graph;
        let mut claims = BTreeMap::new();
        for &id in &self.ids {
            let Some(claim) = g.assertions.get(id) else { continue };
            let value = Relationship {
                claim,
                terms: &self.view.terms[id],
                prerequisites: g.prerequisites.get(id),
                disputed: g.disputed(id),
            };
            claims.insert(id, value);
        }
        claims
    }

    fn neighborhood<'a>(&'a self, links: Vec<&'a CodeReference>) -> Neighborhood<'a> {
        let view = self.view;
        let assertions = self.claims();
        let references = links
            .into_iter()
            .filter(|link| {
                assertions.keys().any(|id| applies(view, &link.target, id, &view.terms[*id]))
            })
            .collect();
        let pending = self
            .ids
            .iter()
            .filter_map(|id| view.graph.pending.get(*id).map(|p| (*id, p)))
            .collect();
        Neighborhood {
            edges: self.groups(),
            assertions,
            pending,
            concepts: self.concepts(),
            uses: self.uses(),
            references,
            notes: view
                .notes
                .iter()
                .filter(|note| {
                    self.ids.iter().any(|id| {
                        view.terms
                            .get(*id)
                            .is_some_and(|terms| applies(view, &note.target, id, terms))
                    })
                })
                .collect(),
        }
    }

    fn render(&self, items: impl Serialize, matches: usize, next: Option<usize>) -> Result<Value> {
        let view = self.view;
        Ok(serde_json::to_value(SearchPage {
            inventory: Inventory {
                graph_name: self.graph,
                version: self.version,
                revision: &view.revision,
                counts: self.totals(),
                questions: &view.graph.questions,
                flows: view.graph.flows.keys().collect(),
                stale_flows: &view.stale_flows,
            },
            stale: view.stale.iter().filter(|id| self.ids.contains(id.as_str())).collect(),
            depth: view.projection.depth,
            max_depth: view.projection.max_depth,
            matches,
            next,
            items,
        })?)
    }
}
