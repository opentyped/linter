use std::collections::BTreeMap;

use graph::Document;

use super::Digest;

/// The texts of the declarations that have one, of what was read, each known by its digest.
pub(crate) struct Texts<'a> {
    /// What the text of each declaration is known by, by its node.
    digests: BTreeMap<u32, Digest>,
    /// Each text once, by what it is known by.
    texts: BTreeMap<Digest, &'a str>,
}

impl Texts<'_> {
    /// What the text of the declaration of `node` is known by, when it has one.
    pub(crate) fn digest(&self, node: u32) -> Option<Digest> {
        self.digests.get(&node).copied()
    }

    /// Each text once, by what it is known by, in the order of that.
    pub(crate) fn by_digest(&self) -> impl Iterator<Item = (Digest, &str)> {
        self.texts.iter().map(|(digest, text)| (*digest, *text))
    }
}

impl<'a> From<&'a [Document]> for Texts<'a> {
    fn from(documents: &'a [Document]) -> Self {
        let (mut digests, mut texts) = (BTreeMap::new(), BTreeMap::new());
        for document in documents {
            let digest = Digest::of(&document.text);
            digests.insert(u32::from(document.declaration), digest);
            texts.insert(digest, document.text.as_str());
        }
        Self { digests, texts }
    }
}
