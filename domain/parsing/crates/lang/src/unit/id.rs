//! A declaration of a file, by its number.

use super::Numbered;

/// A declaration, by its place among those of its file, the file first: the file is 0. Moved
/// after the declarations of other files, it is its place among all of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DeclarationId(u32);

impl DeclarationId {
    /// The file itself.
    pub const FILE: Self = Self(0);

    /// Its place in a list of declarations.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

impl From<u32> for DeclarationId {
    fn from(number: u32) -> Self {
        Self(number)
    }
}

impl From<DeclarationId> for u32 {
    fn from(id: DeclarationId) -> Self {
        id.0
    }
}

impl Numbered for DeclarationId {
    fn after(self, first: u32) -> Self {
        Self(self.0 + first)
    }
}
