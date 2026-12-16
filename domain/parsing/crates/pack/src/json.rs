//! JSON as `JSON.parse` takes it, with the lines things are on.

use anyhow::{Context as _, Result};
pub use jsonc_parser::ast::{ObjectProp, Value};
use jsonc_parser::{CollectOptions, ParseOptions, parse_to_ast};

/// What is JSON, and nothing of what others add to it.
const STRICT: ParseOptions = ParseOptions {
    allow_comments: false,
    allow_loose_object_property_names: false,
    allow_trailing_commas: false,
    allow_missing_commas: false,
    allow_single_quoted_strings: false,
    allow_hexadecimal_numbers: false,
    allow_unary_plus_numbers: false,
    allow_bare_decimal_point_numbers: false,
    allow_extended_string_escapes: false,
    allow_non_finite_numbers: false,
};

/// What `text` says.
///
/// # Errors
///
/// When it is not JSON.
pub fn read(text: &str) -> Result<Value<'_>> {
    parse_to_ast(text, &CollectOptions::default(), &STRICT)?.value.context("an empty file")
}

/// What `text` says, with comments and commas after the last: what some have their settings in.
///
/// # Errors
///
/// When it is not that either.
pub fn relaxed(text: &str) -> Result<Value<'_>> {
    let options = ParseOptions { allow_comments: true, allow_trailing_commas: true, ..STRICT };
    parse_to_ast(text, &CollectOptions::default(), &options)?.value.context("an empty file")
}

/// What `value` is, when it is text.
#[must_use]
pub fn text<'a>(value: &'a Value<'a>) -> Option<&'a str> {
    value.as_string_lit().map(|text| &*text.value)
}

/// What is called `key` in `value`: the last, where several are.
#[must_use]
pub fn get<'a>(value: &'a Value<'a>, key: &str) -> Option<&'a Value<'a>> {
    let all = &value.as_object()?.properties;
    all.iter().rfind(|one| one.name.as_str() == key).map(|one| &one.value)
}

/// The same, when it is text.
#[must_use]
pub fn said<'a>(value: &'a Value<'a>, key: &str) -> Option<&'a str> {
    text(get(value, key)?)
}

/// What `value`, read from `text`, has, when it is an object: each key, its line and its value.
pub fn rows<'a>(
    text: &'a str,
    value: &'a Value<'a>,
) -> impl Iterator<Item = (&'a str, u32, &'a Value<'a>)> {
    let all = value.as_object().map_or(&[][..], |all| &all.properties);
    let last =
        |at: usize| all[at + 1..].iter().all(|one| one.name.as_str() != all[at].name.as_str());
    let rows = all.iter().enumerate().filter(move |(at, _)| last(*at));
    rows.map(|(_, one)| (one.name.as_str(), crate::line(text, one.range.start), &one.value))
}

/// What the list `value` has.
pub fn items<'a>(value: &'a Value<'a>) -> impl Iterator<Item = &'a Value<'a>> {
    value.as_array().into_iter().flat_map(|list| &list.elements)
}

#[cfg(test)]
mod tests {
    use super::{get, read, rows, said};

    #[test]
    fn is_taken_as_managers_take_it() -> anyhow::Result<()> {
        let rocket = ['\\', 'u', 'd', '8', '3', 'd', '\\', 'u', 'd', 'e', '8', '0'];
        let text = format!(
            "{{\n\t\"a\": \"{}\",\n\t\"b\": {{ \"c\": \"1\",\n\"d\": \"2\", \"c\": \"3\" }}\n}}",
            rocket.iter().collect::<String>()
        );
        let all = read(&text)?;
        assert_eq!(said(&all, "a"), Some("\u{1f680}"));
        let inside = get(&all, "b").into_iter().flat_map(|inside| rows(&text, inside));
        let inside: Vec<_> =
            inside.map(|(name, line, value)| (name, line, super::text(value))).collect();
        assert_eq!(inside, [("d", 4, Some("2")), ("c", 4, Some("3"))]);
        for wrong in ["", "{ \"a\": 1, }", "{ a: 1 }", "{} // no"] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
        Ok(())
    }
}
