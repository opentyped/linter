use crate::{line::Line, node::Node, patterns::Patterns, refusal::Refusal};

/// An `except` line of a check: paths, from the root, where the check does not hold, and why.
#[derive(Clone, Debug)]
pub struct Except {
    patterns: Patterns,
    reason: String,
    line: Line,
}

impl Except {
    /// What `node`, an `except` line, says.
    ///
    /// # Errors
    ///
    /// When it has no path, one that is no pattern, no reason, another property or a line inside.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        let patterns = Patterns::read(node.paths()?).map_err(|it| node.refuse(it))?;
        let reason = node.reason()?;
        node.only(&["reason"])?;
        Ok(Self { patterns, reason, line: node.line() })
    }

    /// Its paths.
    #[must_use]
    pub fn patterns(&self) -> &Patterns {
        &self.patterns
    }

    /// Why the check does not hold there.
    #[must_use]
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// Its line in the spec.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }
}
