//! The number of a declaration.

use crate::Node;

/// A declaration, by its number across the project: files in path order, then as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Id(u32);

impl Id {
    /// That of `node`.
    pub(crate) const fn of(node: &Node) -> Self {
        Self(node.id)
    }

    /// Its place among all, from 0.
    pub(crate) const fn index(self) -> usize {
        self.0 as usize
    }
}

impl From<u32> for Id {
    fn from(at: u32) -> Self {
        Self(at)
    }
}

impl From<Id> for u32 {
    fn from(id: Id) -> Self {
        id.0
    }
}
