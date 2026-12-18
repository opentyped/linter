use anyhow::{Context as _, Error, Result, ensure};
use config::Level;
use kdl::KdlNode;

use crate::node;

/// The word of the line that describes a layer.
const DESCRIBE: &str = "describe";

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
    /// When it says no more than a level, or what is no level where one goes.
    pub(crate) fn read(node: &KdlNode) -> Result<Self> {
        let config = node::config(node, &|_| true)?;
        let mut words = config.words().map_err(Error::msg)?;
        config.spent().map_err(Error::msg)?;
        let said =
            words.pop().filter(|said| !said.trim().is_empty() && said.parse::<Level>().is_err());
        let what = said.with_context(|| format!("{DESCRIBE} <level> \"<what it is for>\""))?;
        ensure!(words.len() < 2, "`{DESCRIBE}` takes a level, and what it is for");
        let level = words.pop().map(|level| level.parse().map_err(Error::msg)).transpose()?;
        Ok(Self { what, level })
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
