use std::collections::BTreeMap;

use graph::{DeclarationId, Document};

use super::Digest;

/// What the text of each declaration that has one is known by, by the declaration.
pub(crate) struct DigestMap(BTreeMap<DeclarationId, Digest>);

impl DigestMap {
    /// What the text of `declaration` is known by, when it has one.
    pub(crate) fn get(&self, declaration: DeclarationId) -> Option<Digest> {
        self.0.get(&declaration).copied()
    }
}

impl From<&[Document]> for DigestMap {
    fn from(documents: &[Document]) -> Self {
        Self(documents.iter().map(|it| (it.declaration, Digest::of(&it.text))).collect())
    }
}
