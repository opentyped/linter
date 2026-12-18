use std::collections::{BTreeMap, btree_map::Iter};

use serde::{Deserialize, Serialize};

use crate::digest::Digest;

/// The digest of what each URL answered, by URL, in the order of the URLs.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DigestMap(BTreeMap<String, Digest>);

impl DigestMap {
    /// The digest of what `url` answered.
    #[must_use]
    pub fn get(&self, url: &str) -> Option<&Digest> {
        self.0.get(url)
    }

    /// Has `url` answer `digest`, unless it has one already.
    pub fn keep(&mut self, url: &str, digest: Digest) {
        self.0.entry(url.to_owned()).or_insert(digest);
    }

    /// Each URL and its digest, in the order of the URLs.
    pub fn iter(&self) -> Iter<'_, String, Digest> {
        self.0.iter()
    }
}

impl<'a> IntoIterator for &'a DigestMap {
    type Item = (&'a String, &'a Digest);
    type IntoIter = Iter<'a, String, Digest>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
