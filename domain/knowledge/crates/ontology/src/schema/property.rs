//! Rules for a single property, independent of other fields and relationship endpoints.
use anyhow::{Result, ensure};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

/// A named attribute, optionally restricted to a set of choices.
#[derive(Debug, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
#[schema(as=OntologyProperty)]
pub struct Property {
    /// Storage shape for a single property.
    pub kind: PropertyKind,
    /// Whether every entity of this type needs the property.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// Allowed values for a text property. Omit for unrestricted text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
    /// Explain what the property records.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Restrict names to a declared list, such as columns or from.columns on a relation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values_from: Option<String>,
    /// A parallel list. Both lists must have one item per position.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub same_length_as: Option<String>,
}

/// Property values have the same shape in YAML, JSON and the editor.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
#[schema(as=OntologyPropertyKind)]
pub enum PropertyKind {
    /// A nonempty string.
    Text,
    /// A whole number.
    Integer,
    /// True or false.
    Boolean,
    /// An ordered list of nonempty strings, such as a composite key.
    List,
}

impl PropertyKind {
    fn matches(self, value: &Value) -> bool {
        let text = |item: &Value| item.as_str().is_some_and(|s| !s.trim().is_empty());
        match self {
            Self::Text => text(value),
            Self::Integer => value.is_i64() || value.is_u64(),
            Self::Boolean => value.is_boolean(),
            Self::List => {
                value.as_array().is_some_and(|items| !items.is_empty() && items.iter().all(text))
            }
        }
    }
}

impl Property {
    pub(super) fn validate(&self) -> Result<()> {
        if let Some(description) = &self.description {
            ensure!(!description.trim().is_empty(), "provide a description or omit it");
        }
        if !self.choices.is_empty() {
            ensure!(self.kind == PropertyKind::Text, "only text properties can restrict choices");
            let mut unique = BTreeSet::new();
            ensure!(
                self.choices.iter().all(|text| !text.trim().is_empty() && unique.insert(text)),
                "expected distinct nonempty choices"
            );
        }
        Ok(())
    }

    pub(super) fn accepts(&self, value: &Value) -> Result<()> {
        ensure!(self.kind.matches(value), "expected {:?}", self.kind);
        ensure!(
            self.choices.is_empty() || self.choices.iter().any(|c| c == value),
            "expected one of {}",
            self.choices.join(", ")
        );
        Ok(())
    }
}
