//! How often files name each other, and the files that belong together by it, whatever directory
//! they are in.

use std::{cmp::Reverse, collections::BTreeMap, ops::Deref};

use anyhow::Result;
use leiden_rs::{GraphDataBuilder, Leiden, LeidenConfig};

use crate::{Graph, Target};

/// How often one file names another.
#[derive(Clone, Copy, Debug)]
pub struct Tie {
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
pub struct Ties(pub Vec<Tie>);

impl Deref for Ties {
    type Target = [Tie];

    fn deref(&self) -> &[Tie] {
        &self.0
    }
}

impl Ties {
    /// Those of `graph`, tests left out.
    #[must_use]
    pub fn of(graph: &Graph) -> Self {
        let mut ties = BTreeMap::new();
        for reference in graph.references.iter().filter(|reference| !reference.test) {
            let from = graph.declarations[reference.from.index()].file;
            let (to, sure) = match (reference.to, &reference.target) {
                // Through a re-export, the file that declares it is the one meant.
                (Some(node), _) => (graph.declarations[node.index()].file, true),
                (None, Target::File(file)) => (*file, false),
                _ => continue,
            };
            let known = |file: u32| graph.files[file as usize].language.is_some();
            if to != from && known(from) && known(to) {
                *ties.entry((from, to, sure)).or_default() += 1;
            }
        }
        let tie = |((from, to, sure), count)| Tie { from, to, count, sure };
        Self(ties.into_iter().map(tie).collect())
    }

    /// The files of `graph` that name each other more than they name others, by their paths: every two or more,
    /// the most first.
    ///
    /// # Errors
    ///
    /// When the ties are too many to weigh.
    pub fn clusters<'a>(&self, graph: &'a Graph) -> Result<Vec<Vec<&'a str>>> {
        let mut edges = GraphDataBuilder::new(graph.files.len());
        for Tie { from, to, count, .. } in self.iter().filter(|tie| tie.sure) {
            // The tenth mention says less than the first.
            edges.add_edge(*from as usize, *to as usize, f64::from(*count).sqrt())?;
        }
        // With a seed: the same clusters for the same code.
        let leiden = Leiden::new(LeidenConfig::builder().seed(0).build());
        let groups = leiden.run(&edges.build()?)?.partition;
        let mut clusters: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
        for (file, group) in groups.iter() {
            clusters.entry(group).or_default().push(&graph.files[file].path);
        }
        let mut clusters: Vec<_> = clusters.into_values().filter(|all| all.len() > 1).collect();
        clusters.sort_by_key(|all| Reverse(all.len()));
        Ok(clusters)
    }
}
