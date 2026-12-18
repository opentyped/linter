use std::fmt::{self, Display, Formatter};

/// Where in the text of a spec a line is, counted from 1; shown as `arch.spec:2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Line(u32);

impl Line {
    /// The line of `text` that its byte at `offset` is on.
    pub(crate) fn at(text: &str, offset: usize) -> Self {
        let before = &text.as_bytes()[..offset.min(text.len())];
        // A spec is read whole, as text: it has fewer lines than `u32` counts.
        Self(before.split(|byte| *byte == b'\n').count() as u32)
    }

    /// Its number.
    #[must_use]
    pub fn number(self) -> u32 {
        self.0
    }
}

impl Display for Line {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "arch.spec:{}", self.0)
    }
}
