//! The files of the project as they were read, and what each declares and names.

use std::{iter::successors, ops::Range, sync::Arc};

use crate::Node;
use lang::{DeclarationId, Language, Names, Piece, Suppression};
use word::path::{along, parent};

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
    pub pieces: Vec<Piece>,
    /// What its comments let off.
    pub suppressions: Vec<Suppression>,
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

    /// The file at `path` from the directory of `file`.
    pub(crate) fn beside(self, file: &File, path: &str) -> Option<u32> {
        self.get_by_path(&along(parent(&file.path), path))
    }

    /// The declaration `id`.
    pub(crate) fn node(self, id: DeclarationId) -> &'a Node {
        &self.nodes[id.index()]
    }

    /// The declaration that is the file at `at` itself.
    pub(crate) fn root(self, at: u32) -> DeclarationId {
        self.all[at as usize].nodes.start.into()
    }

    /// The file the declaration `id` is in.
    pub(crate) fn file_of(self, id: DeclarationId) -> u32 {
        self.node(id).file
    }

    /// `rest`, what is named in the file at `at`, by the names used in there: what it exports by
    /// another.
    pub(crate) fn declared_as(self, at: u32, rest: &[String]) -> Vec<String> {
        let exports = &self.names[at as usize].exports;
        let own = rest.first().and_then(|first| exports.get(first));
        own.into_iter().chain(&rest[usize::from(own.is_some())..]).cloned().collect()
    }

    /// What `file` declares, itself first.
    pub(crate) fn nodes_of(self, file: &File) -> &'a [Node] {
        &self.nodes[file.nodes.start as usize..file.nodes.end as usize]
    }

    /// What `node` is in, innermost first.
    pub(crate) fn around(self, node: &'a Node) -> impl Iterator<Item = &'a Node> {
        let outer = move |node: &&'a Node| {
            node.declaration.parent.map(|parent| &self.nodes[parent.index()])
        };
        successors(outer(&node), outer)
    }

    /// The name of `node`, after those of what it is in, the outermost first; not that of its file.
    pub(crate) fn names_of(self, node: &'a Node) -> Vec<&'a str> {
        let around = self.around(node).filter(|node| node.declaration.parent.is_some());
        let mut names: Vec<&str> = std::iter::once(node)
            .chain(around)
            .map(|node| node.declaration.name.as_str())
            .collect();
        names.reverse();
        names
    }
}
