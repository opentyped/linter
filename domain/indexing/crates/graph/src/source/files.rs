//! The files that were read, and what each declares, numbered across all of them.

use std::iter::successors;

use lang::Node;

use super::File;

/// All files, sorted by path, and their declarations, by file and then as written.
#[derive(Clone, Copy)]
pub(crate) struct Files<'a> {
    pub(crate) all: &'a [File],
    pub(crate) nodes: &'a [Node],
}

impl<'a> Files<'a> {
    /// The file at `path`, from the root.
    pub(crate) fn get_by_path(self, path: &str) -> Option<u32> {
        let at = self.all.binary_search_by(|file| file.path.as_str().cmp(path));
        at.ok().map(|at| at as u32)
    }

    /// What `file` declares, itself first.
    pub(crate) fn nodes_of(self, file: &File) -> &'a [Node] {
        &self.nodes[file.nodes.start as usize..file.nodes.end as usize]
    }

    /// What `node` is in, innermost first.
    pub(crate) fn around(self, node: &'a Node) -> impl Iterator<Item = &'a Node> {
        let outer = move |node: &&'a Node| node.parent.map(|parent| &self.nodes[parent as usize]);
        successors(outer(&node), outer)
    }

    /// The name of `node`, after those of what it is in, the outermost first; not that of its file.
    pub(crate) fn names_of(self, node: &'a Node) -> Vec<&'a str> {
        let around = self.around(node).filter(|node| node.parent.is_some());
        let mut names: Vec<&str> =
            std::iter::once(node).chain(around).map(|node| node.name.as_str()).collect();
        names.reverse();
        names
    }
}
