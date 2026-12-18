use super::level::Level;
use crate::{node::Node, refusal::Refusal};

/// What a layer says of itself: what it is for, and how general it is, when it says so.
#[derive(Clone, Debug)]
pub struct Description {
    what: String,
    level: Option<Level>,
}

impl Description {
    /// What `node`, a `describe` line, says.
    ///
    /// # Errors
    ///
    /// When what it is for is not last, blank, or a level; when what goes before is more than one level, or no
    /// level; when it has a property or a line inside.
    pub(crate) fn read(node: Node) -> Result<Self, Refusal> {
        node.read(&|_| true, |setting| {
            let mut texts = setting.texts().map_err(|it| node.refuse(it))?;
            let what = texts
                .pop()
                .filter(|what| !what.trim().is_empty() && what.parse::<Level>().is_err());
            let what = what.ok_or_else(|| node.refuse("describe <level> \"<what it is for>\""))?;
            let level = match &texts[..] {
                [] => None,
                [level] => Some(level.parse().map_err(|no| node.refuse(no))?),
                _ => return Err(node.refuse("`describe` takes a level, and what it is for")),
            };
            Ok(Self { what, level })
        })
    }

    /// What the layer is for.
    #[must_use]
    pub fn what(&self) -> &str {
        &self.what
    }

    /// How general it says it is.
    #[must_use]
    pub fn level(&self) -> Option<Level> {
        self.level
    }
}
