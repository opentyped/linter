use config::{Fraction, Value};
use kdl::{KdlEntry, KdlValue};

/// What `entry` gives a rule: a text, a whole number of 64 bits, a fraction, `#true` or `#false`.
///
/// # Errors
///
/// For `#null`, a number that is neither, and a type annotation.
pub(crate) fn read(entry: &KdlEntry) -> Result<Value, String> {
    if let Some(annotation) = entry.ty() {
        return Err(format!("`({})` is read by nothing: leave it out", annotation.value()));
    }
    let refused = || format!("{} is no whole number of 64 bits, nor a fraction", entry.value());
    Ok(match entry.value() {
        KdlValue::String(text) => Value::Text(text.clone()),
        KdlValue::Integer(number) => Value::Whole(i64::try_from(*number).ok().ok_or_else(refused)?),
        KdlValue::Float(number) => Value::Fraction(Fraction::new(*number).ok_or_else(refused)?),
        KdlValue::Bool(yes) => Value::Flag(*yes),
        KdlValue::Null => return Err("`#null` says nothing: leave it out".to_owned()),
    })
}
