use std::collections::{BTreeMap, HashSet};

use crate::search::Search;

/// How little the first places of a ranking differ: <https://dl.acm.org/doi/10.1145/1571941.1572114>.
const EVEN: f64 = 20.0;

impl Search<'_> {
    /// One ranking of nodes out of several, the first first. A node counts for where it is in each,
    /// and for where its file first is: two that are found in one file speak for both.
    #[must_use]
    pub fn fused(&self, rankings: &[Vec<(u32, f64)>]) -> Vec<u32> {
        let file = |node: u32| self.0.nodes[node as usize].file;
        let (mut nodes, mut files) = (BTreeMap::new(), BTreeMap::new());
        for ranking in rankings {
            let mut seen = HashSet::new();
            for (place, (node, _)) in (0_u32..).zip(ranking) {
                *nodes.entry(*node).or_default() += 1.0 / (EVEN + f64::from(place));
                let place = seen.len() as u32;
                if seen.insert(file(*node)) {
                    *files.entry(file(*node)).or_default() += 1.0 / (EVEN + f64::from(place));
                }
            }
        }
        let whole = |(node, own): (u32, f64)| (node, own + files.get(&file(node)).unwrap_or(&0.0));
        let mut all: Vec<(u32, f64)> = nodes.into_iter().map(whole).collect();
        all.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        all.into_iter().map(|(node, _)| node).collect()
    }
}
