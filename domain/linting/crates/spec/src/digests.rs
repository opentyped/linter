use std::collections::{BTreeMap, btree_map::Iter};

use download::Sha256;
use serde::{Deserialize, Serialize};

/// The SHA-256 of what each URL answered, by URL, in the order of the URLs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DigestMap(BTreeMap<String, Sha256>);

impl DigestMap {
    /// The SHA-256 of what `url` answered.
    #[must_use]
    pub fn get(&self, url: &str) -> Option<Sha256> {
        self.0.get(url).copied()
    }

    /// Has `url` answer `digest`, unless it has one already.
    pub fn keep(&mut self, url: &str, digest: Sha256) {
        self.0.entry(url.to_owned()).or_insert(digest);
    }

    /// Each URL and its SHA-256, in the order of the URLs.
    pub fn iter(&self) -> Iter<'_, String, Sha256> {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a DigestMap {
    type Item = (&'a String, &'a Sha256);
    type IntoIter = Iter<'a, String, Sha256>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
