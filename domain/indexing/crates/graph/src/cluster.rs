//! Files that belong together by what they name, whatever directory they are in.

use std::{cmp::Reverse, collections::BTreeMap};

use anyhow::Result;
use leiden_rs::{GraphDataBuilder, Leiden, LeidenConfig};

use crate::{
    Graph, Node,
    uses::{Link, Uses},
};

/// How many of its nodes a cluster is told by.
const CENTRAL: usize = 5;

/// Files that name each other more than they name others.
#[derive(Debug)]
pub struct Cluster<'a> {
    /// Its files, the most named first.
    pub files: Vec<&'a str>,
    /// What it is told by: what other files name most in it, or its first file.
    pub name: String,
    /// What other files name most in it.
    pub central: Vec<&'a Node>,
    /// The clusters it names, by index, and how often.
    pub uses: BTreeMap<usize, u32>,
}

/// Files that belong together, by what uses what.
pub struct Clusters<'a>(pub &'a Graph);

impl<'a> Clusters<'a> {
    /// Every cluster of two files or more, the largest first.
    ///
    /// # Errors
    ///
    /// When the links are too many to weigh.
    pub fn clusters(&self) -> Result<Vec<Cluster<'a>>> {
        let links: Vec<Link> = Uses(self.0).links().into_iter().filter(|link| link.sure).collect();
        let mut ties = GraphDataBuilder::new(self.0.files.len());
        for Link { from, to, count, .. } in &links {
            // The tenth mention says less than the first.
            ties.add_edge(*from as usize, *to as usize, f64::from(*count).sqrt())?;
        }
        // With a seed: the same clusters for the same code.
        let leiden = Leiden::new(LeidenConfig::builder().seed(0).build());
        let groups = leiden.run(&ties.build()?)?.partition;
        let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (file, group) in groups.iter() {
            members.entry(group).or_default().push(file);
        }
        members.retain(|_, files| files.len() > 1);
        let mut order: Vec<usize> = members.keys().copied().collect();
        order.sort_by_key(|group| Reverse(members[group].len()));
        let named = self.named();
        let mut clusters: Vec<Cluster> =
            order.iter().map(|group| self.cluster(&members[group], &named)).collect();
        let place =
            |file: u32| order.iter().position(|group| *group == groups.community_of(file as usize));
        for Link { from, to, count, .. } in links {
            if let (Some(from), Some(to)) = (place(from), place(to))
                && from != to
            {
                *clusters[from].uses.entry(to).or_default() += count;
            }
        }
        Ok(clusters)
    }

    fn cluster(&self, files: &[usize], named: &[u32]) -> Cluster<'a> {
        let times = |node: &Node| named[node.id as usize];
        let mut files: Vec<_> = files.iter().map(|file| &self.0.files[*file]).collect();
        files.sort_by_key(|file| Reverse(self.0.nodes_of(file).iter().map(times).sum::<u32>()));
        let nodes = files.iter().flat_map(|file| self.0.nodes_of(file));
        let mut central: Vec<&Node> =
            nodes.filter(|node| node.parent.is_some() && times(node) > 0).collect();
        central.sort_by_key(|node| Reverse(times(node)));
        central.truncate(CENTRAL);
        let files: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
        let told: Vec<&str> = central.iter().take(3).map(|node| node.name.as_str()).collect();
        let name = if told.is_empty() { files[0].to_owned() } else { told.join(" · ") };
        Cluster { name, files, central, uses: BTreeMap::new() }
    }

    /// How many times each node is named from another file, tests left out.
    fn named(&self) -> Vec<u32> {
        let mut named = vec![0; self.0.nodes.len()];
        let file = |node: u32| self.0.nodes[node as usize].file;
        for reference in self.0.references.iter().filter(|reference| !reference.test) {
            if let Some(to) = reference.to.filter(|to| file(*to) != file(reference.from)) {
                named[to as usize] += 1;
            }
        }
        named
    }
}
