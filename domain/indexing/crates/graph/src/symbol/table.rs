//! The symbol table of the program.

use super::{
    ArityMap, Imports, MemberMap, NamespaceMap, NestedMap, Overloads, PartialMap, QualifiedMap,
};
use crate::file::Files;

/// The symbol table: the files read, and every declaration and import of them, indexed each way a
/// name is looked for.
pub(crate) struct Table<'a> {
    pub(crate) files: Files<'a>,
    pub(crate) nested: NestedMap<'a>,
    pub(crate) qualified: QualifiedMap<'a>,
    pub(crate) members: MemberMap<'a>,
    pub(crate) namespaces: NamespaceMap<'a>,
    pub(crate) overloads: Overloads,
    pub(crate) imports: Imports<'a>,
    pub(crate) partial: PartialMap,
    pub(crate) arity: ArityMap,
}

impl<'a> Table<'a> {
    /// That of `files`, whose types in parts are one where `bound` says their files are in one
    /// bounded package.
    pub(crate) fn new(files: Files<'a>, bound: impl Fn(u32) -> Option<usize>) -> Self {
        let qualified = QualifiedMap::new(files);
        let arity = ArityMap::new(files);
        Self {
            files,
            nested: NestedMap::new(files),
            partial: PartialMap::new(files, &qualified, &arity, bound),
            qualified,
            members: MemberMap::new(files),
            namespaces: NamespaceMap::new(files),
            overloads: Overloads::new(files),
            imports: Imports::new(files.names),
            arity,
        }
    }

    /// The file `node` is in.
    pub(crate) fn file(&self, node: u32) -> u32 {
        self.files.nodes[node as usize].file
    }

    /// `rest`, what is named in the file at `at`, by the names used in there: what it exports by
    /// another.
    pub(crate) fn inside(&self, at: u32, rest: &[String]) -> Vec<String> {
        let exports = &self.files.names[at as usize].exports;
        let own = rest.first().and_then(|first| exports.get(first));
        own.into_iter().chain(&rest[usize::from(own.is_some())..]).cloned().collect()
    }
}
