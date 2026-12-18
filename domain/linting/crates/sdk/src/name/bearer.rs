/// What bears a name a glob of the spec may take: a word as written, a name in code, where it leads, what it
/// stands for.
pub trait Bearer {
    /// Whether `glob`, matched as words are, names it.
    fn is_named(&self, glob: &str) -> bool;
}

/// A name as it is written: a glob names it when it matches all of it.
impl Bearer for str {
    fn is_named(&self, glob: &str) -> bool {
        super::glob::matches(glob, self)
    }
}
