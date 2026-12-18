//! Files that belong together by what they name, whatever directory they are in.

use std::{cmp::Reverse, collections::BTreeMap};

use anyhow::Result;
use leiden_rs::{GraphDataBuilder, Leiden, LeidenConfig};

use crate::{Graph, Link, Links};

impl Links {
    /// The files of `graph` that name each other more than they name others, by their paths: every two or more,
    /// the most first.
    ///
    /// # Errors
    ///
    /// When the links are too many to weigh.
    pub fn clusters<'a>(&self, graph: &'a Graph) -> Result<Vec<Vec<&'a str>>> {
        let mut ties = GraphDataBuilder::new(graph.files.len());
        for Link { from, to, count, .. } in self.iter().filter(|link| link.sure) {
            // The tenth mention says less than the first.
            ties.add_edge(*from as usize, *to as usize, f64::from(*count).sqrt())?;
        }
        // With a seed: the same clusters for the same code.
        let leiden = Leiden::new(LeidenConfig::builder().seed(0).build());
        let groups = leiden.run(&ties.build()?)?.partition;
        let mut clusters: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
        for (file, group) in groups.iter() {
            clusters.entry(group).or_default().push(&graph.files[file].path);
        }
        let mut clusters: Vec<_> = clusters.into_values().filter(|all| all.len() > 1).collect();
        clusters.sort_by_key(|all| Reverse(all.len()));
        Ok(clusters)
    }
}
