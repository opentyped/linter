use std::sync::OnceLock;

/// A mark set on a part of a line when its reader asked for it. Once set, it is never taken back.
///
/// A `OnceLock` and not a `Cell`, as a line has to be `Sync`: the spec's checks, which hold their lines, are
/// shared by the threads that check. It is never written into a line's text, so a rule's copy of a line starts
/// with no mark set.
#[derive(Clone, Debug, Default)]
pub(crate) struct Mark(OnceLock<()>);

impl Mark {
    /// Sets it: the part was read.
    pub(crate) fn set(&self) {
        self.0.get_or_init(|| ());
    }

    /// Whether it is set: the part was read.
    pub(crate) fn is_set(&self) -> bool {
        self.0.get().is_some()
    }
}
