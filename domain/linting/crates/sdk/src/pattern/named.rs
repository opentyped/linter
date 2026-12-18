/// What a glob of the spec can name.
pub trait Named {
    /// Whether `glob`, matched as words are, names it.
    fn is_named(&self, glob: &str) -> bool;
}

/// A name as it is written: a glob names it when it matches all of it.
impl Named for str {
    fn is_named(&self, glob: &str) -> bool {
        word::matches(glob, self)
    }
}
