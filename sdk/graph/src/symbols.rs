//! What is declared, wherever it is written: in some languages one type may be in several parts.

use std::{
    collections::{BTreeSet, HashMap},
    slice,
    sync::Arc,
};

use lang::{Language, Names, Space};

use crate::{Graph, Target, borders::Borders, declarations::Declarations, found::Found};

/// Types as one thing each.
pub(crate) struct Symbols<'a> {
    graph: &'a Graph,
    /// All parts of each that has several, by every one of them.
    parts: HashMap<u32, Arc<[u32]>>,
    /// Of how many others each generic one is, where that tells it from another of its name.
    arity: HashMap<u32, usize>,
}

impl<'a> Symbols<'a> {
    pub(crate) fn new(
        graph: &'a Graph,
        names: &[Names],
        declarations: &Declarations,
        borders: &Borders,
    ) -> Self {
        let mut all = Self { graph, parts: HashMap::new(), arity: HashMap::new() };
        for (node, space, _) in names.iter().flat_map(|one| one.locals.keys()) {
            let counts = || all.language(*node).is_some_and(|it| it.imports().scope.types.arity);
            if *space == Space::Type && counts() {
                *all.arity.entry(*node).or_default() += 1;
            }
        }
        for nodes in declarations.whole.values().filter(|nodes| nodes.len() > 1) {
            all.join(nodes, borders);
        }
        all
    }

    fn language(&self, node: u32) -> Option<&'a Arc<Language>> {
        let file = self.graph.nodes[node as usize].file;
        self.graph.files[file as usize].language.as_ref()
    }

    /// Makes those of `nodes`, all of one name, one thing that are parts of one.
    fn join(&mut self, nodes: &[u32], borders: &Borders) {
        let mut types: HashMap<_, Vec<u32>> = HashMap::new();
        let parts = |id: u32| self.language(id).is_some_and(|it| it.imports().scope.parts);
        for id in nodes.iter().copied().filter(|id| parts(*id)) {
            let node = &self.graph.nodes[id as usize];
            if node.kind.is_type() {
                let same = (node.kind, self.arity(id), borders.of(node.file));
                types.entry(same).or_default().push(id);
            }
        }
        for parts in types.into_values().filter(|parts| parts.len() > 1) {
            let parts: Arc<[u32]> = parts.into();
            self.parts.extend(parts.iter().map(|part| (*part, Arc::clone(&parts))));
        }
    }

    /// Every part of what `node` is one of.
    pub(crate) fn parts<'s>(&'s self, node: &'s u32) -> &'s [u32] {
        self.parts.get(node).map_or_else(|| slice::from_ref(node), |parts| parts)
    }

    /// Of how many others the type `node` is.
    pub(crate) fn arity(&self, node: u32) -> usize {
        self.arity.get(&node).copied().unwrap_or_default()
    }

    /// Where all of `nodes`, of one name, are: with the first, when they are one thing, or in one
    /// file.
    pub(crate) fn found(&self, nodes: &[u32]) -> Found {
        let parts = nodes.iter().flat_map(|node| self.parts(node));
        let files: BTreeSet<u32> =
            parts.map(|node| self.graph.nodes[*node as usize].file).collect();
        let first = nodes.first().copied();
        let one = first.filter(|first| {
            files.len() == 1 || nodes.iter().all(|node| self.parts(first).contains(node))
        });
        let files: Vec<u32> = files.into_iter().collect();
        let target = match files.as_slice() {
            [] => Target::Unknown,
            [file] => Target::File(*file),
            _ => Target::Several(files),
        };
        Found::at(target, one)
    }
}
