use serde::{Deserialize, Serialize};

/// What a rule is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Subject {
    /// What may use what.
    Architecture,
    /// What code is like.
    Code,
    /// Which files there are.
    Files,
    /// What another tool says.
    Tool,
}
