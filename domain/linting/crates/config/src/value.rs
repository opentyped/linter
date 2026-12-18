use std::fmt;

use serde::{Deserialize, Serialize};

/// A value written in the spec, after a line's name or after a key.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    /// A whole number of 64 bits, with a sign: `3`.
    Whole(i64),
    /// A finite fraction of 64 bits: `0.5`.
    Fraction(f64),
    /// A text: `"snake"`.
    Text(String),
    /// Yes or no: `#true`, `#false`.
    Flag(bool),
}

impl From<&Value> for serde_json::Value {
    fn from(value: &Value) -> Self {
        match value {
            Value::Whole(whole) => Self::from(*whole),
            Value::Fraction(fraction) => Self::from(*fraction),
            Value::Text(text) => Self::from(text.as_str()),
            Value::Flag(yes) => Self::from(*yes),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        serde_json::Value::from(self).fmt(f)
    }
}
