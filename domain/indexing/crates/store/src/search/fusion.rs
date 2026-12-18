use std::collections::{BTreeMap, HashSet};

use crate::code::{Declaration, declaration};

/// The k of reciprocal rank fusion: how little the first places of a ranking differ.
/// <https://dl.acm.org/doi/10.1145/1571941.1572114>
const K: f64 = 20.0;

/// What is found, by the rankings added: each counts for where it is in each ranking, and for where its file
/// first is in each, so that two that are found in one file speak for both.
#[derive(Default)]
pub(crate) struct Fusion {
    /// What is found, and how much its places count.
    found: BTreeMap<declaration::Id, (Declaration, f64)>,
    /// The paths of their files, and how much their first places count.
    files: BTreeMap<String, f64>,
}

impl Fusion {
    /// How many places of a ranking are fused: what is after them says next to nothing.
    pub(crate) const PLACES: u32 = 1000;

    /// Has `ranking`, the first first, count.
    pub(crate) fn add(&mut self, ranking: Vec<Declaration>) {
        let (mut seen, mut first) = (HashSet::new(), 0.0);
        for (place, one) in (0_u32..).zip(ranking) {
            if seen.insert(one.path.clone()) {
                *self.files.entry(one.path.clone()).or_insert(0.0) += 1.0 / (K + first);
                first += 1.0;
            }
            self.found.entry(one.id).or_insert((one, 0.0)).1 += 1.0 / (K + f64::from(place));
        }
    }

    /// All that was found, the most first; of two that count the same, the one declared first.
    pub(crate) fn ranked(self) -> Vec<Declaration> {
        let Self { found, files } = self;
        // Each was added with its file.
        let whole = |(one, own): (Declaration, f64)| {
            let file = files[&one.path];
            (one, own + file)
        };
        let mut all: Vec<(Declaration, f64)> = found.into_values().map(whole).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.id.cmp(&b.0.id)));
        all.into_iter().map(|(one, _)| one).collect()
    }
}
