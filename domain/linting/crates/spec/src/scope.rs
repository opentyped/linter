use crate::{line::Line, node::Node, patterns::Patterns, refusal::Refusal};

/// The files a line of paths names: an `ignore` line, what is not looked at; a `tests` line, what more is test
/// code; or an `except` line of a check, where it does not hold.
#[derive(Clone, Debug)]
pub struct Scope {
    patterns: Patterns,
    line: Line,
}

impl Scope {
    /// What `node`, a `tests` line, names: paths alone.
    ///
    /// # Errors
    ///
    /// When a path is no pattern, or it has a property or a line inside.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        let patterns = Patterns::read(node.texts()?).map_err(|it| node.refuse(it))?;
        node.only(&[])?;
        Ok(Self { patterns, line: node.line() })
    }

    /// What `node`, an `ignore` or `except` line, names: one path or more, and why.
    ///
    /// # Errors
    ///
    /// When it has no path, one that is no pattern, no reason, another property or a line inside.
    pub(crate) fn justified(node: Node) -> Result<Self, Refusal> {
        let patterns = Patterns::read(node.paths()?).map_err(|it| node.refuse(it))?;
        node.reason()?;
        node.only(&["reason"])?;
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
