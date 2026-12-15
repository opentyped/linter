//! What agents ask of the graph.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashSet},
};

use crate::{Graph, Kind, Node, Reference, Target};

/// How often one file names another.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    /// The file that names, an index into [`Graph::files`].
    pub from: u32,
    /// The file that is named.
    pub to: u32,
    /// How often.
    pub count: u32,
    /// Whether it is that file, and not just something in its package or module: a name that
    /// a macro makes, a module of many files.
    pub sure: bool,
}

impl Graph {
    /// The nodes whose name and path have every word of `query` and whose name has one, the
    /// best first: by how much of the name that is, then by how often it is named. A glob
    /// matches names.
    #[must_use]
    pub fn find(&self, query: &str) -> Vec<&Node> {
        let (glob, words) = (query.contains('*'), word::split(query));
        let mut named = vec![0_u32; self.nodes.len()];
        for to in self.references.iter().filter_map(|reference| reference.to) {
            named[to as usize] += 1;
        }
        let score = |node: &Node| {
            let name = word::split(&node.name);
            let hits = words.iter().filter(|word| name.contains(word)).count();
            let rest = || word::split(self.path(node));
            let all = || hits == words.len() || missing(&words, &name, &rest());
            let is = if glob { word::matches(query, &node.name) } else { hits > 0 && all() };
            is.then(|| (node.name == query, hits * 8 / name.len().max(1), named[node.id as usize]))
        };
        let scored = self.nodes.iter().filter_map(|node| Some((score(node)?, node)));
        let mut scored: Vec<_> = scored.collect();
        scored.sort_by_key(|(score, node)| (Reverse(*score), node.id));
        scored.into_iter().map(|(_, node)| node).collect()
    }

    /// What `node` and everything in it names outside itself.
    #[must_use]
    pub fn dependencies(&self, node: &Node) -> Vec<&Reference> {
        let inside = self.below(node);
        let references = self.references_of(&self.files[node.file as usize]).iter();
        once(references.filter(|reference| {
            let within = reference.to.is_some_and(|to| inside.contains(&to));
            inside.contains(&reference.from) && !within
        }))
    }

    /// What names `node`, or something in it, from outside.
    #[must_use]
    pub fn dependents(&self, node: &Node) -> Vec<&Reference> {
        let inside = self.below(node);
        let whole = node.parent.is_none();
        once(self.references.iter().filter(|reference| {
            let file = whole && reference.target == Target::File(node.file);
            let within = reference.to.is_some_and(|to| inside.contains(&to));
            (file || within) && !inside.contains(&reference.from)
        }))
    }

    /// How many times each file names each other one, tests left out.
    #[must_use]
    pub fn links(&self) -> Vec<Link> {
        let mut links = BTreeMap::new();
        for reference in self.references.iter().filter(|reference| !reference.test) {
            let from = self.nodes[reference.from as usize].file;
            let (to, sure) = match (reference.to, &reference.target) {
                // Through a re-export, the file that declares it is the one meant.
                (Some(node), _) => (self.nodes[node as usize].file, true),
                (None, Target::File(file)) => (*file, false),
                _ => continue,
            };
            let known = |file: u32| self.files[file as usize].language.is_some();
            if to != from && known(from) && known(to) {
                *links.entry((from, to, sure)).or_default() += 1;
            }
        }
        let link = |((from, to, sure), count)| Link { from, to, count, sure };
        links.into_iter().map(link).collect()
    }

    /// `node` and everything in it. A type has what its `impl`s in the same file have.
    fn below(&self, node: &Node) -> HashSet<u32> {
        let mut inside = HashSet::from([node.id]);
        for other in self.nodes_of(&self.files[node.file as usize]) {
            let beside = other.kind == Kind::Impl && other.parent == node.parent;
            let of = beside && other.name == node.name;
            if of || other.parent.is_some_and(|parent| inside.contains(&parent)) {
                inside.insert(other.id);
            }
        }
        inside
    }
}

/// Whether every one of `words` that is not in `name` is in `path`.
fn missing(words: &[String], name: &[String], path: &[String]) -> bool {
    words.iter().all(|word| name.contains(word) || path.contains(word))
}

/// Each text from each node once.
fn once<'a>(references: impl Iterator<Item = &'a Reference>) -> Vec<&'a Reference> {
    let mut seen = HashSet::new();
    references
        .filter(|reference| seen.insert((reference.from, reference.name.text.as_str())))
        .collect()
}
