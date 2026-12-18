/// What a glob of the spec is matched against: a word as written, a name in code, where it leads, what it
/// stands for.
pub trait Subject {
    /// Whether `glob`, matched as words are, names it.
    fn is_named(&self, glob: &str) -> bool;
}

/// A name as it is written: a glob names it when it matches all of it.
impl Subject for str {
    fn is_named(&self, glob: &str) -> bool {
        super::glob::matches(glob, self)
    }
}
