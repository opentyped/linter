use std::sync::OnceLock;

/// Whether a part of a line was asked for. It only ever goes from unread to read.
///
/// A `OnceLock` and not a `Cell`, as a line has to be `Sync`: the spec's checks, which hold their lines, are
/// shared by the threads that check. It is never written into a line's text, so a rule's copy of a line starts
/// with nothing read.
#[derive(Clone, Debug, Default)]
pub(crate) struct Mark(OnceLock<()>);

impl Mark {
    /// Marks it read.
    pub(crate) fn set(&self) {
        self.0.get_or_init(|| ());
    }

    /// Whether it was read.
    pub(crate) fn is_set(&self) -> bool {
        self.0.get().is_some()
    }
}
