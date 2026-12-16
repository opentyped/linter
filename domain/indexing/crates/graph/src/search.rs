//! Finding declarations by name.

use std::cmp::Reverse;

use crate::{Graph, Node};

/// What code is looked for by: its names, and its words.
pub struct Search<'a>(pub &'a Graph);

impl<'a> Search<'a> {
    /// The nodes whose name and path have every word of `query` and whose name has one, the
    /// best first: by how much of the name that is, then by how often it is named. A glob
    /// matches names.
    #[must_use]
    pub fn find(&self, query: &str) -> Vec<&'a Node> {
        let (glob, words) = (query.contains('*'), word::split(query));
        let mut named = vec![0_u32; self.0.nodes.len()];
        for to in self.0.references.iter().filter_map(|reference| reference.to) {
            named[to as usize] += 1;
        }
        let score = |node: &Node| {
            let name = word::split(&node.name);
            let hits = words.iter().filter(|word| name.contains(word)).count();
            let rest = || word::split(self.0.path(node));
            let all = || hits == words.len() || missing(&words, &name, &rest());
            let is = if glob { word::matches(query, &node.name) } else { hits > 0 && all() };
            is.then(|| (node.name == query, hits * 8 / name.len().max(1), named[node.id as usize]))
        };
        let scored = self.0.nodes.iter().filter_map(|node| Some((score(node)?, node)));
        let mut scored: Vec<_> = scored.collect();
        scored.sort_by_key(|(score, node)| (Reverse(*score), node.id));
        scored.into_iter().map(|(_, node)| node).collect()
    }
}

/// Whether every one of `words` that is not in `name` is in `path`.
fn missing(words: &[String], name: &[String], path: &[String]) -> bool {
    words.iter().all(|word| name.contains(word) || path.contains(word))
}
