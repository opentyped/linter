use std::{
    cmp::Reverse,
    collections::BTreeMap,
    fmt::{self, Display, Formatter},
    vec::IntoIter,
};

/// How many there are of each of something: the most first, and those as many in their own order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CountMap<K>(BTreeMap<K, usize>);

impl<K: Ord> CountMap<K> {
    /// Whether it counts nothing.
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How many there are of `key`.
    pub(super) fn get(&self, key: &K) -> usize {
        self.0.get(key).copied().unwrap_or_default()
    }
}

impl<K: Ord + Display> CountMap<K> {
    /// Each, with how many there are of it, a line each: `serde (4)`.
    pub(super) fn lines(&self) -> impl Iterator<Item = String> {
        self.into_iter().map(|(key, count)| format!("{key} ({count})"))
    }
}

/// Each, with how many there are of it: the most first, and those as many in their own order.
impl<'a, K: Ord> IntoIterator for &'a CountMap<K> {
    type Item = (&'a K, usize);
    type IntoIter = IntoIter<(&'a K, usize)>;

    fn into_iter(self) -> Self::IntoIter {
        let mut counts: Vec<(&K, usize)> =
            self.0.iter().map(|(key, count)| (key, *count)).collect();
        // As they are in their own order already, those as many stay so.
        counts.sort_by_key(|(_, count)| Reverse(*count));
        counts.into_iter()
    }
}

impl<K: Ord> FromIterator<K> for CountMap<K> {
    fn from_iter<T: IntoIterator<Item = K>>(iter: T) -> Self {
        let mut counts = BTreeMap::new();
        for key in iter {
            *counts.entry(key).or_default() += 1;
        }
        Self(counts)
    }
}

/// How many of each, the most first: `2 .ts, 1 .sql`.
impl<K: Ord + Display> Display for CountMap<K> {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let counts: Vec<String> =
            self.into_iter().map(|(key, count)| format!("{count} {key}")).collect();
        f.write_str(&counts.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::{super::extension::Extension, CountMap};

    #[test]
    fn says_the_most_first() {
        let extensions: CountMap<Extension> =
            ["a/b.ts", "c.sql", "d.ts", "Makefile"].map(Extension::from).into_iter().collect();
        assert_eq!(extensions.to_string(), "2 .ts, 1 .sql, 1 Makefile");
    }
}
