use setting::Setting;

use crate::{globs::Globs, line::Line, node::Node, refusal::Refusal};

/// The files a line of paths names: an `ignore` line, what is not looked at; a `tests` line, what more is test
/// code; or an `except` line of a check, where it does not hold.
#[derive(Clone, Debug)]
pub struct Scope {
    globs: Globs,
    line: Line,
}

impl Scope {
    /// What `node`, a `tests` line, names: paths alone.
    ///
    /// # Errors
    ///
    /// When a path is no glob, or it has anything else.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        node.read(&|_| true, |setting| Self::of(node, setting))
    }

    /// What `node`, an `ignore` or `except` line, names: one path or more, and why.
    ///
    /// # Errors
    ///
    /// When it has no path, one that is no glob, no reason, or anything else.
    pub(crate) fn justified(node: Node) -> Result<Self, Refusal> {
        node.read(&|_| true, |setting| {
            let scope = Self::of(node, setting)?;
            if scope.globs.iter().next().is_none() {
                return Err(node.refuse(format!("`{}` names no path", node.word())));
            }
            let reason: Option<String> =
                setting.property("reason").map_err(|it| node.refuse(it))?;
            match reason {
                Some(reason) if !reason.trim().is_empty() => Ok(scope),
                _ => Err(node.refuse(format!("`{}` needs a reason", node.word()))),
            }
        })
    }

    /// The paths of `setting`, the line of `node`.
    fn of(node: Node, setting: &Setting) -> Result<Self, Refusal> {
        let texts = setting.texts().map_err(|it| node.refuse(it))?;
        let globs = Globs::read(texts.iter().map(String::as_str));
        Ok(Self { globs: globs.map_err(|it| node.refuse(it))?, line: node.line() })
    }

    /// Its paths.
    #[must_use]
    pub fn globs(&self) -> &Globs {
        &self.globs
    }

    /// Its line in the spec.
    #[must_use]
    pub fn line(&self) -> Line {
        self.line
    }
}
