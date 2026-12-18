//! What holds the numbers of a file's declarations.

/// What holds the numbers of a file's declarations, counted from 0 in the file: it can be
/// moved to where the file's declarations start among many.
pub trait Numbered {
    /// The same, with every number of a declaration moved by `first`: how many declarations
    /// come before the file's.
    #[must_use]
    fn after(self, first: u32) -> Self;
}

impl<T: Numbered> Numbered for Option<T> {
    fn after(self, first: u32) -> Self {
        self.map(|one| one.after(first))
    }
}

impl<T: Numbered> Numbered for Vec<T> {
    fn after(self, first: u32) -> Self {
        self.into_iter().map(|each| each.after(first)).collect()
    }
}
