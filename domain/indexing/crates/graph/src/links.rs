//! How often files name each other.

use std::{collections::BTreeMap, ops::Deref};

use crate::{Graph, Target};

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

/// How often each file names each other one.
#[derive(Clone, Debug, Default)]
pub struct Links(pub Vec<Link>);

impl Deref for Links {
    type Target = [Link];

    fn deref(&self) -> &[Link] {
        &self.0
    }
}

impl Links {
    /// Those of `graph`, tests left out.
    #[must_use]
    pub fn of(graph: &Graph) -> Self {
        let mut links = BTreeMap::new();
        for reference in graph.references.iter().filter(|reference| !reference.test) {
            let from = graph.nodes[reference.from as usize].file;
            let (to, sure) = match (reference.to, &reference.target) {
                // Through a re-export, the file that declares it is the one meant.
                (Some(node), _) => (graph.nodes[node as usize].file, true),
                (None, Target::File(file)) => (*file, false),
                _ => continue,
            };
            let known = |file: u32| graph.files[file as usize].language.is_some();
            if to != from && known(from) && known(to) {
                *links.entry((from, to, sure)).or_default() += 1;
            }
        }
        let link = |((from, to, sure), count)| Link { from, to, count, sure };
        Self(links.into_iter().map(link).collect())
    }
}
