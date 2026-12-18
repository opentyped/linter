use std::sync::OnceLock;

/// A tick against a part of a line: it was asked for. Once made it is never taken back.
///
/// A `OnceLock` and not a `Cell`, as a line has to be `Sync`: the spec's checks, which hold their lines, are
/// shared by the threads that check. It is never written into a line's text, so a rule's copy of a line starts
/// with nothing ticked.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tick(OnceLock<()>);

impl Tick {
    /// Ticks it.
    pub(crate) fn set(&self) {
        self.0.get_or_init(|| ());
    }

    /// Whether it is ticked.
    pub(crate) fn is_set(&self) -> bool {
        self.0.get().is_some()
    }
}
