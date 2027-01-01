use std::fmt::{self, Display, Formatter};

/// Where in the text of a spec a line is; shown as `stopslop.spec:2`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Line(pub(crate) position::Line);

impl Line {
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
