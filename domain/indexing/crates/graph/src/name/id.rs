//! The number of a declaration across the project.

/// A declaration, by its number across the project: files in path order, then as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Id(u32);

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
