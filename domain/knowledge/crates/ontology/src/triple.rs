//! A relation retains its participants and meaning at every display depth.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// The force of a statement, independent of grammatical polarity.
#[derive(
    Debug, Clone, PartialEq, Eq, Copy, Default, Serialize, Deserialize, JsonSchema, utoipa::ToSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Descriptive assertion.
    #[default]
    Descriptive,
    /// An obligation.
    Required,
    /// An explicit permission.
    Permitted,
    /// An explicit prohibition.
    Prohibited,
}

impl Triple {
    /// The action named by a prerequisite's `before` field.
    pub(crate) fn action(&self) -> String {
        self.predicate.replace(' ', "_")
    }
}

/// A directed subject, predicate and object with optional named participants.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Triple {
    /// Actor or source concept.
    pub subject: String,
    /// Infinitive verb.
    pub predicate: String,
    /// Target concept.
    pub object: String,
    /// Named participants and details defined by the relation, such as a foreign key's columns.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub roles: BTreeMap<String, Value>,
    /// True for negated propositions.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub negative: bool,
    /// Requirement, permission, prohibition or description.
    #[serde(default)]
    pub mode: Mode,
}
