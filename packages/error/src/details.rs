use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
/// One input field that failed its check.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub struct Field {
    /// The field's path in the input: `status`, `items.0.note`.
    pub field: String,
    /// What is wrong with it, for people.
    pub message: String,
}

/// What a client needs past the reason: the fields that failed their check
/// and string metadata (`{"scope": "…"}`). Each part is absent when empty.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub struct Details {
    /// The input fields that failed their check.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// Metadata of the reason, as strings.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub metadata: BTreeMap<String, String>,
}

impl Details {
    /// Whether it holds nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty() && self.metadata.is_empty()
    }
}
