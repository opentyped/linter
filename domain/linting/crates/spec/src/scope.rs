use config::Config;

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
    /// When a path is no pattern, or it has anything else.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        node.read(&|_| true, |config| Self::of(node, config))
    }

    /// What `node`, an `ignore` or `except` line, names: one path or more, and why.
    ///
    /// # Errors
    ///
    /// When it has no path, one that is no pattern, no reason, or anything else.
    pub(crate) fn justified(node: Node) -> Result<Self, Refusal> {
        node.read(&|_| true, |config| {
            let scope = Self::of(node, config)?;
            if scope.patterns.iter().next().is_none() {
                return Err(node.refuse(format!("`{}` names no path", node.word())));
            }
            let reason: Option<String> = config.prop("reason").map_err(|it| node.refuse(it))?;
            match reason {
                Some(reason) if !reason.trim().is_empty() => Ok(scope),
                _ => Err(node.refuse(format!("`{}` needs a reason", node.word()))),
            }
        })
    }

    /// The paths of `config`, the line of `node`.
    fn of(node: Node, config: &Config) -> Result<Self, Refusal> {
        let texts = config.texts().map_err(|it| node.refuse(it))?;
        let patterns = Patterns::read(texts.iter().map(String::as_str));
        Ok(Self { patterns: patterns.map_err(|it| node.refuse(it))?, line: node.line() })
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
