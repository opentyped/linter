use crate::{line::Line, node::Node, patterns::Patterns, reason::Reason, refusal::Refusal};

/// An `ignore` line: paths that are not looked at, from the root, and why.
#[derive(Clone, Debug)]
pub struct Ignore {
    patterns: Patterns,
    reason: String,
    line: Line,
}

impl Ignore {
    /// What `node`, an `ignore` line, says.
    ///
    /// # Errors
    ///
    /// When it has no path, one that is no pattern, no reason, another property or a line inside.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        let patterns = Patterns::read(node.paths()?)
            .map_err(|path| node.refuse(Reason::Pattern(path.to_owned())))?;
        let reason = node.reason()?;
        node.only(&["reason"])?;
        Ok(Self { patterns, reason, line: node.line() })
    }

    /// Its paths.
    #[must_use]
    pub fn patterns(&self) -> &Patterns {
        &self.patterns
    }

    /// Why they are not looked at.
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
