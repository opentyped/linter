//! What is declared, wherever it is written: in some languages one type may be in several parts.

use lang::DeclarationId;
use std::{
    collections::{BTreeSet, HashMap},
    slice,
    sync::Arc,
};

use super::{ArityMap, QualifiedMap};
use crate::{FileId, unit::Units};

/// Of each type written in several parts, all of them, by every one.
pub(crate) struct PartialMap(HashMap<DeclarationId, Arc<[DeclarationId]>>);

impl PartialMap {
    pub(crate) fn new(
        units: Units,
        qualified: &QualifiedMap,
        arity: &ArityMap,
        bound: impl Fn(FileId) -> Option<usize>,
    ) -> Self {
        let mut all = HashMap::new();
        for nodes in qualified.all().filter(|nodes| nodes.len() > 1) {
            let mut types: HashMap<_, Vec<DeclarationId>> = HashMap::new();
            let parts = |id: DeclarationId| {
                let file = &units.files[units.file_of(id).index()];
                file.language.as_ref().is_some_and(|it| it.definition.modules.scope.parts)
            };
            for id in nodes.iter().copied().filter(|id| parts(*id)) {
                let node = units.declaration(id);
                if node.syntax.kind.is_type() {
                    let same = (node.syntax.kind, arity.of(id), bound(node.file));
                    types.entry(same).or_default().push(id);
                }
            }
            for parts in types.into_values().filter(|parts| parts.len() > 1) {
                let parts: Arc<[DeclarationId]> = parts.into();
                all.extend(parts.iter().map(|part| (*part, Arc::clone(&parts))));
            }
        }
        Self(all)
    }

    /// Every part of what `node` is one of.
    pub(crate) fn of<'s>(&'s self, node: &'s DeclarationId) -> &'s [DeclarationId] {
        self.0.get(node).map_or_else(|| slice::from_ref(node), |parts| parts)
    }

    /// The files all of `nodes`, of one name, are in, and the first of them when they are one thing,
    /// or in one file.
    pub(crate) fn spread(
        &self,
        units: Units,
        nodes: &[DeclarationId],
    ) -> (Vec<FileId>, Option<DeclarationId>) {
        let parts = nodes.iter().flat_map(|node| self.of(node));
        let files: BTreeSet<FileId> = parts.map(|node| units.file_of(*node)).collect();
        let first = nodes.first().copied();
        let one = first.filter(|first| {
            files.len() == 1 || nodes.iter().all(|node| self.of(first).contains(node))
        });
        (files.into_iter().collect(), one)
    }
}
