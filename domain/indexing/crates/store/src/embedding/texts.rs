use std::collections::{BTreeMap, btree_map::Iter};

use super::Digest;
use crate::search::Document;

/// The texts of the declarations, each once, by what it is known by.
pub(crate) struct TextMap<'a>(BTreeMap<Digest, &'a str>);

impl<'a> From<&'a [Document]> for TextMap<'a> {
    fn from(documents: &'a [Document]) -> Self {
        Self(documents.iter().map(|it| (Digest::of(&it.text), it.text.as_str())).collect())
    }
}

impl<'b, 'a> IntoIterator for &'b TextMap<'a> {
    type Item = (&'b Digest, &'b &'a str);
    type IntoIter = Iter<'b, Digest, &'a str>;

    /// Each text, by what it is known by, in the order of that.
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
