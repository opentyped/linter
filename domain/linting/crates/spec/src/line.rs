use std::fmt::{self, Display, Formatter};

/// Where in the text of a spec a line is; shown as `stopslop.spec:2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Line(position::Line);

impl Line {
    /// The line of `text` that its byte at `offset` is on.
    pub(crate) fn at(text: &str, offset: usize) -> Self {
        let before = &text.as_bytes()[..offset.min(text.len())];
        // A spec is read whole, as text: it has fewer lines than `u32` counts.
        Self(position::Line::from(before.split(|byte| *byte == b'\n').count() as u32))
    }

    /// The line of the spec's text it is.
    #[must_use]
    pub fn number(self) -> position::Line {
        self.0
    }
}

impl Display for Line {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "stopslop.spec:{}", self.0)
    }
}
