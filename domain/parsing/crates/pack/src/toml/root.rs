use ::toml::{
    Spanned,
    de::{DeTable, DeValue},
};
use anyhow::Result;

use super::Item;
use crate::Text;

/// The table at the top of a TOML text, which TOML calls its root table, read from the text.
pub struct Root<'a> {
    text: &'a Text,
    table: Spanned<DeValue<'a>>,
}

impl<'a> Root<'a> {
    /// `text`, read.
    ///
    /// # Errors
    ///
    /// When it is not TOML, with the line where it is not.
    pub fn read(text: &'a Text) -> Result<Self> {
        let table = DeTable::parse(text.content())?;
        let span = table.span();
        Ok(Self { text, table: Spanned::new(span, DeValue::Table(table.into_inner())) })
    }

    /// The table, as an item to ask what is in it.
    #[must_use]
    pub fn item(&self) -> Item<'_> {
        Item::new(&self.table, self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::Root;
    use crate::{Line, Text, toml::Item};

    #[test]
    fn finds_what_is_written() -> anyhow::Result<()> {
        let text =
            Text::from("[package]\nname = \"a\"\nversion = 1\n[workspace]\nmembers = [\"b\", 2]\n");
        let root = Root::read(&text)?;
        let root = root.item();
        assert_eq!(root.at(&["package", "name"]).and_then(Item::text), Some("a"));
        assert_eq!(root.at(&["package", "version"]).and_then(Item::text), None);
        assert!(root.at(&["package", "name", "more"]).is_none());
        let members = root.at(&["workspace", "members"]).into_iter().flat_map(Item::texts);
        assert_eq!(members.collect::<Vec<_>>(), ["b"]);
        let keys = root.at(&["package"]).into_iter().flat_map(Item::entries);
        let keys: Vec<_> = keys.map(|(key, _)| (key.name, key.line)).collect();
        assert_eq!(keys, [("name", Line::from(2)), ("version", Line::from(3))]);
        let broken = Root::read(&Text::from("[package")).err();
        assert!(broken.is_some_and(|error| error.to_string().contains("line 1")));
        Ok(())
    }
}
