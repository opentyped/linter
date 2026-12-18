//! TOML, as manifests are written in it.

use ::toml::de::DeValue;

use crate::Text;

/// What is at `keys`, joined by `.`, in `value`.
#[must_use]
pub fn at<'a>(value: &'a DeValue<'a>, keys: &str) -> Option<&'a DeValue<'a>> {
    keys.split('.').try_fold(value, |value, key| Some(value.get(key)?.get_ref()))
}

/// The text there.
#[must_use]
pub fn said<'a>(value: &'a DeValue<'a>, keys: &str) -> Option<&'a str> {
    at(value, keys)?.as_str()
}

/// What the table `value` has, each key with its line in `text`.
pub fn rows<'a>(
    text: &'a Text,
    value: &'a DeValue<'a>,
) -> impl Iterator<Item = (&'a str, u32, &'a DeValue<'a>)> {
    let rows = value.as_table().into_iter().flatten();
    rows.map(|(key, value)| {
        (&**key.get_ref(), text.line_of(key.span().start).into(), value.get_ref())
    })
}

/// The texts in the list at `keys` in `value`.
pub fn texts<'a>(value: &'a DeValue<'a>, keys: &str) -> impl Iterator<Item = String> + use<'a> {
    let list = at(value, keys).and_then(DeValue::as_array).into_iter().flatten();
    list.filter_map(|one| Some(one.get_ref().as_str()?.to_owned()))
}
