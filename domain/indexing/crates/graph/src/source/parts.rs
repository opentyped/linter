//! What is declared, wherever it is written: in some languages one type may be in several parts.

use std::{
    collections::{BTreeSet, HashMap},
    slice,
    sync::Arc,
};

use super::{Arity, Wholes};
use crate::{Graph, Target, whole::Whole};

/// Of each type written in several parts, all of them, by every one.
pub(crate) struct Parts(HashMap<u32, Arc<[u32]>>);

impl Parts {
    pub(crate) fn new(
        graph: &Graph,
        wholes: &Wholes,
        arity: &Arity,
        bound: impl Fn(u32) -> Option<usize>,
    ) -> Self {
        let mut all = HashMap::new();
        for nodes in wholes.all().filter(|nodes| nodes.len() > 1) {
            let mut types: HashMap<_, Vec<u32>> = HashMap::new();
            let parts = |id: u32| {
                let file = &graph.files[graph.nodes[id as usize].file as usize];
                file.language.as_ref().is_some_and(|it| it.imports().scope.parts)
            };
            for id in nodes.iter().copied().filter(|id| parts(*id)) {
                let node = &graph.nodes[id as usize];
                if node.kind.is_type() {
                    let same = (node.kind, arity.of(id), bound(node.file));
                    types.entry(same).or_default().push(id);
                }
            }
            for parts in types.into_values().filter(|parts| parts.len() > 1) {
                let parts: Arc<[u32]> = parts.into();
                all.extend(parts.iter().map(|part| (*part, Arc::clone(&parts))));
            }
        }
        Self(all)
    }

    /// Every part of what `node` is one of.
    pub(crate) fn of<'s>(&'s self, node: &'s u32) -> &'s [u32] {
        self.0.get(node).map_or_else(|| slice::from_ref(node), |parts| parts)
    }

    /// Where all of `nodes` of `graph`, of one name, are: with the first, when they are one thing, or in one file.
    pub(crate) fn found(&self, graph: &Graph, nodes: &[u32]) -> Whole {
        let parts = nodes.iter().flat_map(|node| self.of(node));
        let files: BTreeSet<u32> = parts.map(|node| graph.nodes[*node as usize].file).collect();
        let first = nodes.first().copied();
        let one = first.filter(|first| {
            files.len() == 1 || nodes.iter().all(|node| self.of(first).contains(node))
        });
        Whole::at(Target::of(files.into_iter().collect()), one)
    }
}
