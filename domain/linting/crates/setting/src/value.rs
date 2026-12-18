use std::fmt;

use serde::{Deserialize, Serialize};

use crate::Float;

/// A value written in the spec, after a line's name or after a key. Its kinds are KDL's, but for `#null`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    /// A whole number of 64 bits, with a sign: `3`.
    // Read back first: a float would take `3` too, as `3.0`.
    Integer(i64),
    /// A number written with a point: `0.5`.
    Float(Float),
    /// A text: `"snake"`.
    Text(String),
    /// Yes or no: `#true`, `#false`.
    Flag(bool),
}

impl From<&Value> for serde_json::Value {
    fn from(value: &Value) -> Self {
        match value {
            Value::Integer(integer) => Self::from(*integer),
            Value::Float(float) => Self::from(f64::from(*float)),
            Value::Text(text) => Self::from(text.as_str()),
            Value::Flag(yes) => Self::from(*yes),
        }
    }
}

/// It as the spec writes it: `3`, `0.5`, `"forty"`, `#true`.
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Flag(yes) => write!(f, "#{yes}"),
            // A number is written in JSON as in KDL, and a text in the same quotes, escaped as JSON escapes it.
            other => serde_json::Value::from(other).fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Value;
    use crate::Float;

    #[test]
    fn is_shown_as_the_spec_writes_it() {
        let shown = [Value::Integer(3), Value::Text("forty".into()), Value::Flag(true)];
        assert_eq!(shown.map(|value| value.to_string()), ["3", "\"forty\"", "#true"]);
        let floats = [0.5, 2.0].map(|number| Float::new(number).map(Value::Float));
        assert_eq!(
            floats.map(|value| value.map(|value| value.to_string())),
            [Some("0.5".into()), Some("2.0".into())]
        );
    }
}
