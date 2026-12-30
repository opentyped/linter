//! Project complete claims without coalescing their evidence, behavior or conditions.
use crate::{Concept, Graph};
use anyhow::{Context, Result};
use serde::Serialize;
use std::collections::BTreeMap;

/// A displayed relationship. Its members retain their own meanings and conditions.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Edge {
    /// Displayed noun, verb and noun identities. Homonyms remain distinct.
    pub ids: [String; 3],
    /// Terms at the selected depth.
    pub labels: [String; 3],
    /// Concrete assertion IDs in this group.
    pub members: Vec<String>,
}

/// A read-only view over the active graph at one level of detail.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Projection {
    /// Current lexical depth.
    pub depth: usize,
    /// The deepest selected meaning or unresolved term.
    pub max_depth: usize,
    /// Every active assertion belongs to exactly one edge.
    pub edges: Vec<Edge>,
    /// Attribution for the bundled vocabulary and its parent relationships.
    pub vocabulary_license: &'static str,
}

impl Projection {
    /// Group a validated graph by meaning. Pin individual concepts to a different depth.
    ///
    /// # Errors
    /// An assertion references a concept absent from the supplied inventory.
    pub fn new(
        graph: &Graph,
        concepts: &BTreeMap<String, Concept>,
        depth: Option<usize>,
        pins: &BTreeMap<String, usize>,
    ) -> Result<Self> {
        let max_depth = concepts.values().map(Concept::depth).max().unwrap_or(0);
        let depth = depth.unwrap_or(max_depth).min(max_depth);
        let mut groups = BTreeMap::new();
        for (id, assertion) in &graph.assertions {
            let [subject, verb, object] = assertion.terms().map(|term| {
                let level = *pins.get(&term).unwrap_or(&depth);
                concepts
                    .get(&term)
                    .with_context(|| format!("unknown concept {term} in {id}"))
                    .map(|concept| concept.at(&term, level))
            });
            let senses = [subject?, verb?, object?];
            let ids = senses.each_ref().map(|s| s.id.clone());
            let edge = groups.entry(ids.clone()).or_insert_with(|| Edge {
                ids,
                labels: senses.map(|s| s.label),
                members: Vec::new(),
            });
            edge.members.push(id.clone());
        }
        let mut edges = groups.into_values().collect::<Vec<_>>();
        edges.sort_by(|a, b| a.labels.cmp(&b.labels));
        let vocabulary_license = include_str!("../../../vocabulary/license.txt");
        Ok(Self { depth, max_depth, edges, vocabulary_license })
    }
}
