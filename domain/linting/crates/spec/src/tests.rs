use crate::{line::Line, node::Node, patterns::Patterns, reason::Reason, refusal::Refusal};

/// A `tests` line: paths, from the root, that are test code beside what a language says is.
#[derive(Clone, Debug)]
pub struct Tests {
    patterns: Patterns,
    line: Line,
}

impl Tests {
    /// What `node`, a `tests` line, says.
    ///
    /// # Errors
    ///
    /// When a path is no pattern, or it has a property or a line inside.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        let patterns = Patterns::read(node.texts()?)
            .map_err(|path| node.refuse(Reason::Pattern(path.to_owned())))?;
        node.only(&[])?;
        Ok(Self { patterns, line: node.line() })
    }

    /// Its paths.
    #[must_use]
    pub fn patterns(&self) -> &Patterns {
        &self.patterns
    }

    /// Its line in the spec.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }
}
