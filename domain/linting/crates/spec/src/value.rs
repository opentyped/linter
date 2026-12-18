use config::Value;
use kdl::{KdlEntry, KdlValue};

use crate::reason::Reason;

/// What `entry` gives a rule: a text, a whole number of 64 bits, a fraction, `#true` or `#false`.
///
/// # Errors
///
/// For `#null`, a number that is neither, and a type annotation.
pub(crate) fn read(entry: &KdlEntry) -> Result<Value, Reason> {
    if let Some(annotation) = entry.ty() {
        return Err(Reason::Annotation(annotation.value().to_owned()));
    }
    let refused = || Reason::Number(entry.value().to_string());
    Ok(match entry.value() {
        KdlValue::String(text) => Value::Text(text.clone()),
        KdlValue::Integer(number) => Value::Whole(i64::try_from(*number).ok().ok_or_else(refused)?),
        KdlValue::Float(fraction) if fraction.is_finite() => Value::Fraction(*fraction),
        KdlValue::Float(_) => return Err(refused()),
        KdlValue::Bool(yes) => Value::Flag(*yes),
        KdlValue::Null => return Err(Reason::Null),
    })
}
