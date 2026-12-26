//! How often files name each other, and the files that belong together by it, whatever directory
//! they are in.

use std::{cmp::Reverse, collections::BTreeMap, ops::Deref};

use anyhow::Result;
use leiden_rs::{GraphDataBuilder, Leiden, LeidenConfig};

use crate::{FileId, Graph, Target};

/// How often one file names another.
#[derive(Clone, Copy, Debug)]
pub struct Tie {
    /// The file that names.
    pub from: FileId,
    /// The file that is named.
    pub to: FileId,
    /// How often.
    pub count: u32,
    /// Whether a declaration of that file is named: not only the file, as of a name a macro makes
    /// or of a module of many files.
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
        for (from, to, reference) in Self::references(graph) {
            let sure = reference.target.declaration().is_some();
            *ties.entry((from, to, sure)).or_default() += 1;
        }
        let tie = |((from, to, sure), count)| Tie { from, to, count, sure };
        Self(ties.into_iter().map(tie).collect())
    }

    /// Individual cross-file references behind the map, with source lines for drill-down.
    pub fn references(graph: &Graph) -> impl Iterator<Item = (FileId, FileId, &crate::Reference)> {
        graph.references.iter().filter(|reference| !reference.test).filter_map(|reference| {
            let from = graph.declarations[reference.from.index()].file;
            let to = match &reference.target {
                Target::Declaration { id, .. } => graph.declarations[id.index()].file,
                Target::File { file, .. } => *file,
                _ => return None,
            };
            let known = |file: FileId| graph.files[file.index()].language.is_some();
            (to != from && known(from) && known(to)).then_some((from, to, reference))
        })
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
            edges.add_edge(from.index(), to.index(), f64::from(*count).sqrt())?;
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
