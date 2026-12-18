/// What a manifest says of something it may leave to others: a version, or a range of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stated<T> {
    /// Not here: what it inherits from may say it.
    Unsaid,
    /// It depends on what is not in the texts given.
    Unknown,
    /// As written.
    Said(T),
}

impl<T> From<Option<T>> for Stated<T> {
    /// Said when there is one, and else unsaid.
    fn from(said: Option<T>) -> Self {
        said.map_or(Self::Unsaid, Self::Said)
    }
}
