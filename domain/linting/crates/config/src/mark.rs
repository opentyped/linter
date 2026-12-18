use std::sync::OnceLock;

/// Whether a part of a line was asked for. It only ever goes from unread to read.
///
/// A `OnceLock` and not a `Cell`, as the host checks lines on many threads and a line has to be `Sync`. It is never
/// written into a line's text, so a rule's copy of a line starts with nothing read.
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
