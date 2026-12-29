use serde::{Deserialize, Serialize};

/// A spec, and what is found with it.
#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[schema(as = RuleExample)]
pub struct Example {
    /// Its checks, without what names modules.
    pub spec: String,
    /// What is said of the files it is held against.
    pub findings: String,
}
