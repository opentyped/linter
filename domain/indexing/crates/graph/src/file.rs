//! The files of the project as they were read, and what each declares and names.

use std::{iter::successors, ops::Range, sync::Arc};

use lang::{Allow, Language, Names, Node, Syntax};

/// A file of the project.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// Its path from the root, with `/`.
    pub path: String,
    /// Its language; `None` when no language knows it.
    pub language: Option<Arc<Language>>,
    /// Whether all of it is test code.
    pub test: bool,
    /// The line of the first part that did not parse, and is missing from the graph; 0 when all is.
    pub broken: Option<u32>,
    /// Its nodes, itself first; none when nothing is known of it.
    pub nodes: Range<u32>,
    /// Its code, in source order.
    pub syntax: Vec<Syntax>,
    /// What its comments let off.
    pub allows: Vec<Allow>,
    /// Its references; a package's manifest has its dependencies.
    pub references: Range<u32>,
}

/// All files, sorted by path, their declarations, by file and then as written, and what each
/// names.
#[derive(Clone, Copy)]
pub(crate) struct Files<'a> {
    pub(crate) all: &'a [File],
    pub(crate) nodes: &'a [Node],
    /// By file.
    pub(crate) names: &'a [Names],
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
