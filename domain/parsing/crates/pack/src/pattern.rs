/// A glob that takes directories in, or leaves them out: `*` is any name, `**` any number of
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// Those it takes are in.
    Include(String),
    /// Those it takes are out, though an earlier one took them.
    Exclude(String),
}

impl Pattern {
    /// `text` as a manager writes one: one after `!` leaves out.
    #[must_use]
    pub fn written(text: &str) -> Self {
        text.strip_prefix('!')
            .map_or_else(|| Self::Include(text.to_owned()), |glob| Self::Exclude(glob.to_owned()))
    }
}
