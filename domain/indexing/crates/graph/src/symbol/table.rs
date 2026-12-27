//! The symbol table of the program.

use lang::DeclarationId;

use super::{
    ArityMap, ImportMap, MemberMap, NamespaceMap, NestedMap, Overloads, PartialMap, PreludeMap,
    QualifiedMap,
};
use crate::{FileId, unit::Units};

/// The symbol table: every declaration and import of the program, indexed each way a name is
/// looked for.
pub(crate) struct Table<'a> {
    pub(crate) nested: NestedMap<'a>,
    pub(crate) qualified: QualifiedMap<'a>,
    pub(crate) members: MemberMap<'a>,
    pub(crate) namespaces: NamespaceMap<'a>,
    pub(crate) overloads: Overloads,
    pub(crate) imports: ImportMap<'a>,
    pub(crate) prelude: PreludeMap<'a>,
    pub(crate) partial: PartialMap,
    pub(crate) arity: ArityMap,
}

impl<'a> Table<'a> {
    /// That of `units`, which `imports` and `prelude` give names to, whose types in parts are one
    /// where `bound` says their files are in one bounded package.
    pub(crate) fn new(
        units: Units<'a>,
        imports: ImportMap<'a>,
        prelude: PreludeMap<'a>,
        bound: impl Fn(FileId) -> Option<usize>,
    ) -> Self {
        let qualified = QualifiedMap::new(units);
        let arity = ArityMap::new(units);
        let overloads = Overloads::new(units, &imports);
        Self {
            nested: NestedMap::new(units, &overloads),
            partial: PartialMap::new(units, &qualified, &arity, bound),
            qualified,
            members: MemberMap::new(units, &overloads),
            namespaces: NamespaceMap::new(units),
            overloads,
            imports,
            prelude,
            arity,
        }
    }

    /// What the type `of` has by `name` itself, in each part it is written in.
    pub(crate) fn has(&self, of: DeclarationId, name: &str) -> Vec<DeclarationId> {
        let parts = self.partial.of(&of).iter();
        parts.flat_map(|part| self.members.has(*part, name)).copied().collect()
    }
}
