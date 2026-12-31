//! A typed noun keeps its identity across claims in a graph.
use crate::Concept;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// A noun with a type from its graph's ontology.
#[derive(Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as=KnowledgeEntity)]
pub struct Entity {
    /// A type from the chosen ontology.
    #[serde(rename = "type")]
    pub kind: String,
    /// Optional exact noun sense. Omit for a domain-specific term.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sense: Option<String>,
    /// Values of properties declared by the type.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub properties: BTreeMap<String, Value>,
}

impl Entity {
    /// Stable concrete noun ID used by notes and implementation links.
    #[must_use]
    pub fn concept(&self, name: &str) -> String {
        Concept::id(name, "n", self.sense.as_deref())
    }
}
