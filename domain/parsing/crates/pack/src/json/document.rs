use anyhow::{Context as _, Result};
use jsonc_parser::{CollectOptions, ParseOptions, ast, parse_to_ast};

use super::Value;
use crate::Text;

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

/// A JSON text, read.
pub struct Document<'a> {
    text: &'a Text,
    root: ast::Value<'a>,
}

impl<'a> Document<'a> {
    /// `text`, read as JSON is, and nothing of what others add to it.
    ///
    /// # Errors
    ///
    /// When it is not JSON, or empty.
    pub fn strict(text: &'a Text) -> Result<Self> {
        Self::read(text, &STRICT)
    }

    /// `text`, read as JSON with comments: comments, and commas after the last, are allowed.
    ///
    /// # Errors
    ///
    /// When it is not that either, or empty.
    pub fn jsonc(text: &'a Text) -> Result<Self> {
        let options = ParseOptions { allow_comments: true, allow_trailing_commas: true, ..STRICT };
        Self::read(text, &options)
    }

    fn read(text: &'a Text, options: &ParseOptions) -> Result<Self> {
        let read = parse_to_ast(text.content(), &CollectOptions::default(), options)?;
        Ok(Self { text, root: read.value.context("an empty file")? })
    }

    /// The value it is.
    #[must_use]
    pub fn root(&self) -> Value<'_> {
        Value::new(&self.root, self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::{Document, Value};
    use crate::{Line, Text};

    #[test]
    fn is_read_as_managers_read_it() -> anyhow::Result<()> {
        let rocket = ['\\', 'u', 'd', '8', '3', 'd', '\\', 'u', 'd', 'e', '8', '0'];
        let text = format!(
            "{{\n\t\"a\": \"{}\",\n\t\"b\": {{ \"c\": \"1\",\n\"d\": \"2\", \"c\": \"3\" }}\n}}",
            rocket.iter().collect::<String>()
        );
        let text = Text::from(text.as_str());
        let document = Document::strict(&text)?;
        let root = document.root();
        assert_eq!(root.at("a").and_then(Value::text), Some("\u{1f680}"));
        let inside = root.at("b").into_iter().flat_map(Value::entries);
        let inside: Vec<_> =
            inside.map(|(key, value)| (key.name, key.line, value.text())).collect();
        assert_eq!(inside, [("d", Line::from(4), Some("2")), ("c", Line::from(4), Some("3"))]);
        for wrong in ["", "{ \"a\": 1, }", "{ a: 1 }", "{} // no"] {
            assert!(Document::strict(&Text::from(wrong)).is_err(), "{wrong}");
        }
        Document::jsonc(&Text::from("{ \"a\": 1, } // yes"))?;
        Ok(())
    }
}
