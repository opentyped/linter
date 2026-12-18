use std::fmt::{self, Display, Formatter};

use crate::{line::Line, node::Node, refusal::Refusal};

/// Where a file the spec names is, as written at its line: a URL, or a path from the root.
#[derive(Clone, Debug)]
pub struct Address {
    text: String,
    line: Line,
}

impl Address {
    /// What `node`, a `language` or `architect` line, names.
    ///
    /// # Errors
    ///
    /// When it is not one text, and nothing else.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        let text =
            node.read(&|_| true, |setting| setting.argument().map_err(|it| node.refuse(it)))?;
        Ok(Self::new(text, node.line()))
    }

    /// `text`, written at `line`.
    pub(crate) fn new(text: String, line: Line) -> Self {
        Self { text, line }
    }

    /// It as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Its line in the spec.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }
}

impl Display for Address {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        f.write_str(&self.text)
    }
}
