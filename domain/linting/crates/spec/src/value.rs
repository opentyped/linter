use kdl::{KdlEntry, KdlValue};

use crate::reason::Reason;

/// What a check's line gives its rule: a text, a whole number of 64 bits, a fraction, `#true` or `#false`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    /// A text.
    Text(String),
    /// A whole number.
    Integer(i64),
    /// A fraction.
    Fraction(f64),
    /// `#true` or `#false`.
    Bool(bool),
}

impl Value {
    /// What `entry` gives.
    ///
    /// # Errors
    ///
    /// For `#null`, a number that is neither, and a type annotation.
    pub(crate) fn read(entry: &KdlEntry) -> Result<Self, Reason> {
        if let Some(annotation) = entry.ty() {
            return Err(Reason::Annotation(annotation.value().to_owned()));
        }
        let refused = || Reason::Number(entry.value().to_string());
        Ok(match entry.value() {
            KdlValue::String(text) => Self::Text(text.clone()),
            KdlValue::Integer(number) => {
                Self::Integer(i64::try_from(*number).ok().ok_or_else(refused)?)
            }
            KdlValue::Float(fraction) if fraction.is_finite() => Self::Fraction(*fraction),
            KdlValue::Float(_) => return Err(refused()),
            KdlValue::Bool(yes) => Self::Bool(*yes),
            KdlValue::Null => return Err(Reason::Null),
        })
    }
}

impl From<Value> for serde_json::Value {
    fn from(value: Value) -> Self {
        match value {
            Value::Text(text) => Self::from(text),
            Value::Integer(number) => Self::from(number),
            Value::Fraction(fraction) => Self::from(fraction),
            Value::Bool(yes) => Self::from(yes),
        }
    }
}
