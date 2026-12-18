//! How much of a declaration is test code.

/// How much of a declaration is test code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Test {
    /// All of it: it is marked as test code, or is in what is.
    All,
    /// This many of its lines: those of what is marked as test code in it.
    Lines(u32),
}

impl Default for Test {
    fn default() -> Self {
        Self::Lines(0)
    }
}
