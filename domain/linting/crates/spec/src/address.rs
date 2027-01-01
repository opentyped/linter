use std::fmt::{self, Display, Formatter};

use crate::{line::Line, mistake::Mistake, node::Node};

/// Where a file the spec names is, as written at its line: a URL, or a path from the root.
#[derive(Clone, Debug)]
pub struct Address {
    text: String,
    line: Line,
}

impl Address {
    /// Read a language or architect address and refuse a duplicate in the same list.
    pub(crate) fn add(all: &mut Vec<Self>, node: Node) -> Result<(), Mistake> {
        let text: String = node.read(|setting| setting.argument().map_err(|it| node.refuse(it)))?;
        if all.iter().any(|known| known.text == text) {
            return Err(node.refuse(format!("{} `{text}` is given twice", node.word())));
        }
        all.push(Self::new(text, node.line()));
        Ok(())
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
