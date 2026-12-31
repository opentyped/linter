//! Select concrete claims before paging and formatting their evidence.
use crate::{CodeReference, KnowledgeView, Target};
use ontology::{Assertion, Edge, norm};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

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

#[derive(Clone, Default, Deserialize, JsonSchema)]
pub(super) struct Filter {
    /// Return only the project's selected overview relationships, in reading order.
    #[serde(default)]
    overview: bool,
    /// Require a citation from this document ID, for example "goal".
    document: Option<String>,
    /// Match text in nouns, verbs, participants, quotations or proposed explanations.
    query: Option<String>,
    /// Inspect an entity by name, an assertion ID, a concept ID or a displayed sense ID.
    pub(super) focus: Option<String>,
    /// Show only claims of this origin.
    origin: Option<Origin>,
    /// Restrict to a repository path that implements a concept or assertion.
    path: Option<String>,
    /// Limit linked code to this declaration. Accepts qualified names.
    declaration: Option<String>,
}

impl Filter {
    pub(super) fn resolve(&self, view: &KnowledgeView) -> Self {
        let mut filter = self.clone();
        if let Some(name) = &self.focus {
            let key = norm(name);
            let entities = &view.entities.entity_ids;
            if let Some((_, id)) = entities.iter().find(|(label, _)| norm(label) == key) {
                filter.focus = Some(id.clone());
            }
        }
        filter
    }

    pub(super) fn matches<'a>(
        &self,
        view: &'a KnowledgeView,
        links: &[&CodeReference],
    ) -> Vec<&'a str> {
        let query = self.query.as_deref().map(norm);
        let mut selected = self.active(view, links, query.as_deref());
        if self.overview {
            let matches: BTreeSet<_> = selected.into_iter().collect();
            let ordered = view.graph.guide.overview.iter().map(String::as_str);
            return ordered.filter(|id| matches.contains(id)).collect();
        }
        selected.extend(self.candidates(view, query.as_deref()));
        selected
    }

    fn active<'a>(
        &self,
        view: &'a KnowledgeView,
        links: &[&CodeReference],
        query: Option<&str>,
    ) -> Vec<&'a str> {
        let matches = |edge: &Edge, id: &str| {
            self.includes(view, edge, id)
                && self.linked(view, links, id)
                && self.matches_claim(query, &view.graph.assertions[id])
        };
        let mut selected = Vec::new();
        for edge in &view.projection.edges {
            let ids = edge.members.iter().filter(|id| matches(edge, id));
            selected.extend(ids.map(String::as_str));
        }
        selected
    }

    fn includes(&self, view: &KnowledgeView, edge: &Edge, id: &str) -> bool {
        let proposed = view.graph.assertions[id].proposal.is_some();
        let kind = if proposed { Origin::Proposed } else { Origin::Sourced };
        self.origin.is_none_or(|o| o == kind)
            && self.focus.as_ref().is_none_or(|key| {
                key == id || view.entities.terms[id].contains(key) || edge.ids.contains(key)
            })
    }

    fn matches_claim(&self, query: Option<&str>, item: &Assertion) -> bool {
        self.document.as_ref().is_none_or(|doc| item.evidence.iter().any(|e| &e.document == doc))
            && matches_text(query, item)
    }

    fn linked(&self, view: &KnowledgeView, links: &[&CodeReference], id: &str) -> bool {
        (self.path.is_none() && self.declaration.is_none())
            || links.iter().any(|r| applies(&r.target, id, &view.entities.terms[id]))
    }

    pub(super) fn links<'a>(&self, view: &'a KnowledgeView) -> Vec<&'a CodeReference> {
        let name = self.declaration.as_deref().map(|n| n.replace("::", "."));
        view.references
            .iter()
            .filter(|link| {
                self.path.as_ref().is_none_or(|p| p == &link.anchor.location.path)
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
        || t.roles.iter().any(|(role, value)| {
            norm(&value.to_string()).contains(text) || norm(role).contains(text)
        })
        || item.evidence.iter().any(|e| norm(&e.quote).contains(text))
        || item.proposal.as_ref().is_some_and(|reason| norm(reason).contains(text))
}

fn applies(target: &Target, id: &str, terms: &[String]) -> bool {
    match target {
        Target::Concept(term) => terms.contains(term),
        Target::Assertion(key) => key == id,
        Target::Step { .. } => false,
    }
}
