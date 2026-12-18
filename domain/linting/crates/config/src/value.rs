use std::fmt;

use serde::{Deserialize, Serialize};

use crate::Fraction;

/// A value written in the spec, after a line's name or after a key.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Value {
    /// A whole number of 64 bits, with a sign: `3`.
    // Read back first: a fraction would take `3` too, as `3.0`.
    Whole(i64),
    /// A number with a fraction: `0.5`.
    Fraction(Fraction),
    /// A text: `"snake"`.
    Text(String),
    /// Yes or no: `#true`, `#false`.
    Flag(bool),
}

impl From<&Value> for serde_json::Value {
    fn from(value: &Value) -> Self {
        match value {
            Value::Whole(whole) => Self::from(*whole),
            Value::Fraction(fraction) => Self::from(f64::from(*fraction)),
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
    use crate::Fraction;

    #[test]
    fn is_shown_as_the_spec_writes_it() {
        let shown = [Value::Whole(3), Value::Text("forty".into()), Value::Flag(true)];
        assert_eq!(shown.map(|value| value.to_string()), ["3", "\"forty\"", "#true"]);
        let fractions = [0.5, 2.0].map(|number| Fraction::new(number).map(Value::Fraction));
        assert_eq!(
            fractions.map(|value| value.map(|value| value.to_string())),
            [Some("0.5".into()), Some("2.0".into())]
        );
    }
}
