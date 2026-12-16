//! What uses what.

use std::collections::{BTreeMap, HashSet};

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

/// What uses what.
pub struct Uses<'a>(pub &'a Graph);

impl<'a> Uses<'a> {
    /// What `node` and everything in it names outside itself.
    #[must_use]
    pub fn dependencies(&self, node: &Node) -> Vec<&'a Reference> {
        let inside = self.below(node);
        let references = self.0.references_of(&self.0.files[node.file as usize]).iter();
        once(references.filter(|reference| {
            let within = reference.to.is_some_and(|to| inside.contains(&to));
            inside.contains(&reference.from) && !within
        }))
    }

    /// What names `node`, or something in it, from outside.
    #[must_use]
    pub fn dependents(&self, node: &Node) -> Vec<&'a Reference> {
        let inside = self.below(node);
        let whole = node.parent.is_none();
        once(self.0.references.iter().filter(|reference| {
            let file = whole && reference.target == Target::File(node.file);
            let within = reference.to.is_some_and(|to| inside.contains(&to));
            (file || within) && !inside.contains(&reference.from)
        }))
    }

    /// How many times each file names each other one, tests left out.
    #[must_use]
    pub fn links(&self) -> Vec<Link> {
        let mut links = BTreeMap::new();
        for reference in self.0.references.iter().filter(|reference| !reference.test) {
            let from = self.0.nodes[reference.from as usize].file;
            let (to, sure) = match (reference.to, &reference.target) {
                // Through a re-export, the file that declares it is the one meant.
                (Some(node), _) => (self.0.nodes[node as usize].file, true),
                (None, Target::File(file)) => (*file, false),
                _ => continue,
            };
            let known = |file: u32| self.0.files[file as usize].language.is_some();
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
        for other in self.0.nodes_of(&self.0.files[node.file as usize]) {
            let beside = other.kind == Kind::Impl && other.parent == node.parent;
            let of = beside && other.name == node.name;
            if of || other.parent.is_some_and(|parent| inside.contains(&parent)) {
                inside.insert(other.id);
            }
        }
        inside
    }
}

/// Each text from each node once.
fn once<'a>(references: impl Iterator<Item = &'a Reference>) -> Vec<&'a Reference> {
    let mut seen = HashSet::new();
    references
        .filter(|reference| seen.insert((reference.from, reference.name.text.as_str())))
        .collect()
}
