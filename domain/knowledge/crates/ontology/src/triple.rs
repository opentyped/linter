//! A relation retains its participants and meaning at every display depth.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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

/// Additional event role beyond the subject and object.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    JsonSchema,
    utoipa::ToSchema,
)]
#[serde(deny_unknown_fields)]
pub struct Participant {
    /// Semantic role such as recipient.
    pub role: String,
    /// Name from the requirement.
    pub entity: String,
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
    /// Additional named roles in the same event.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub participants: Vec<Participant>,
    /// True for negated propositions.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub negative: bool,
    /// Requirement, permission, prohibition or description.
    #[serde(default)]
    pub mode: Mode,
}
