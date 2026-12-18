//! Renumbering what holds the numbers of a file's declarations.

/// Renumbering what holds the numbers of a file's declarations, counted from 0 in the file:
/// moving them to where the file's declarations start among many.
pub trait Renumber {
    /// The same, with every number of a declaration moved by `first`: how many declarations
    /// come before the file's.
    #[must_use]
    fn after(self, first: u32) -> Self;
}

impl<T: Renumber> Renumber for Option<T> {
    fn after(self, first: u32) -> Self {
        self.map(|one| one.after(first))
    }
}

impl<T: Renumber> Renumber for Vec<T> {
    fn after(self, first: u32) -> Self {
        self.into_iter().map(|each| each.after(first)).collect()
    }
}
